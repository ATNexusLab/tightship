+++
name = "frontend"
description = "Use when planning, building, changing, or reviewing interface code: where its files go, screens, components, state, data, styling, mobile, and accessibility."
+++

# Frontend

The rules below are the finish a reviewer expects without having to ask for it. Each one is a convention: a
decision the project records in its `AGENTS.md` replaces it. Read the screen's requirements and the nearby
code before changing component boundaries, rendering, or navigation, and use the project's design system.

**Read on every screen task:** [`mobile.md`](mobile.md) before writing the layout, and
[`verification.md`](verification.md) before calling the work done. A screen is designed at phone width
first; a desktop-only screen is a bug unless the project says it supports desktop only.

**Read when a screen is created or redesigned:** [`new-screen.md`](new-screen.md), before planning it. It has
the arrangements to draw, the draft the user chooses from, and the critique of the built screen.

## The project's layers

The rules below hold for every stack. The structure and the traps of each one sit in a file per layer:
read the file of each layer the project uses, found in its `package.json` and its config files, before
planning where a file goes and before writing code. A project with none of them reads
[`layers/html.md`](layers/html.md).

| Layer | The project has | Read |
| --- | --- | --- |
| UI library | `react` | [`layers/react.md`](layers/react.md) |
| UI library | `vue` | [`layers/vue.md`](layers/vue.md) |
| UI library | `svelte` | [`layers/svelte.md`](layers/svelte.md) |
| UI library | `@angular/core`, `angular.json` | [`layers/angular.md`](layers/angular.md) |
| UI library | none of the above | [`layers/html.md`](layers/html.md) |
| Framework | `next` | [`layers/next.md`](layers/next.md) |
| Framework | `react-router` | [`layers/react-router.md`](layers/react-router.md) |
| Framework | `@tanstack/react-router` | [`layers/tanstack-router.md`](layers/tanstack-router.md) |
| Framework | `nuxt` | [`layers/nuxt.md`](layers/nuxt.md) |
| Framework | `@sveltejs/kit` | [`layers/sveltekit.md`](layers/sveltekit.md) |
| Framework | `astro` | [`layers/astro.md`](layers/astro.md) |
| Styling | `tailwindcss` | [`layers/tailwind.md`](layers/tailwind.md) and [`layers/css.md`](layers/css.md) |
| Styling | `sass`, `*.scss` files | [`layers/scss.md`](layers/scss.md) and [`layers/css.md`](layers/css.md) |
| Styling | any other | [`layers/css.md`](layers/css.md) |

## Where files go

The "Structure" section of the project's framework has the tree, what the official docs fix, and what
they leave open. With no framework, it is the one of the UI library.

- **The tree is where a new project starts**, and where a reorganization starts when the user rejects the
  current structure. A project with a pattern of its own keeps it.
- **A tree is not a list to fill.** A folder is created with its first file, and one marked "only when"
  waits for that case.
- **Any other framework or router** follows its official docs on project structure, found and read first.
  The plan names the page used.

Where each piece goes and when a file splits follow the contract's "Where code goes".

## Components and files

- **A screen is born split by block.** A large form or screen is one component per block of the screen,
  its state in a hook or store, and its pure logic in a plain module, each file readable in one sitting.
  There is no fixed line cap: split by subject when a file gathers too many subjects, never to hit a number.
- **A repeated visual piece is a component.** Its styles live inside it, and a variant is a prop. Never
  keep a constant holding a string of classes, or assemble a variant by joining such strings. A piece that
  makes sense outside where it was born (a pill button, a selector, a menu item, a row icon) is a generic
  component in the shared components folder; a domain piece stays in its module.
- **Each state value has one source of truth**, kept with the owner that controls its lifetime. Derive
  what can be derived instead of syncing a copy.
- **Navigation is restorable.** Reload, deep links, sharing, and back and forward work for every view that
  should support them; a filter, tab, or page a user would share lives in the URL.

## Data and rendering

- **Changing screens never waits for the server.** The new screen appears at once with a skeleton of its
  final size, and its data streams in. Never hold navigation on a server-side await: the old screen standing
  still reads as a hung site.
- **A screen action never waits on a slow third party.** A quote, a label, an email, or an invoice leaves
  the request path for a background job, and the screen says it is being done.
- **Requests that do not depend on each other run concurrently**; a dependent one waits for its input. Every
  input that changes a response is part of its cache key, and a mutation refreshes the data it changed.
- **Overlapping requests are handled**: a stale response never overwrites a newer one, and a request the
  user abandoned is cancelled. An optimistic update is reconciled, or rolled back on failure.
- **Permissions and validation are enforced at the trusted boundary.** Credentials stay out of client code,
  and data that crosses a boundary is treated as input, including values used in markup, links, or
  navigation.

## Interaction and feedback

- **Every state a user can meet is drawn**: loading as a skeleton of the final size, empty, error, partial,
  and offline. A local failure leaves the rest of the screen usable, and nothing shifts the layout when it
  arrives.
- **The user never sees a raw server response.** An action the server can refuse (print, export, download)
  goes through the screen's client: a refusal becomes a message in the user's language, with a recovery
  action when there is one. A direct link to an endpoint that can refuse shows the error payload in a tab.
- **A file is fetched before any tab opens.** The screen opens the tab or starts the download only once the
  file arrived; never open a tab up front and close it on failure, which makes the screen flicker. When the
  browser blocks the late open, show a message with an action that opens the file on the user's tap.
- **An action button shows only when the action can succeed**, shows a pending label while it runs, and
  cannot fire twice.
- **Forms keep what the user typed** on a failed submission. Field errors sit next to their field;
  validation runs when it helps the user act, not on every keystroke of a field still being typed.

## Finish

- **Every control centers its content by an explicit rule.** A control with a minimum height (button,
  select, pill, field, badge) uses `display: inline-flex; align-items: center` on itself, and an absolutely
  placed icon or dot uses `top: 50%; translate: 0 -50%`. Never trust the default alignment, and check that
  the centering moves with a style moved into a shared component.
- **The grid is exact.** In a form or a dialog, label and field share the same columns (`auto 1fr`); a pair
  of related fields sits in the same column; a field is never wider or narrower than its column, and a
  selector's list is as wide as its field. No blank area exists without a reason.
- **Every control that changes state animates the change**, in 150 to 250 ms: a segmented control's
  background slides to the option, a tab's underline moves, a menu indicator slides, a popover fades and
  rises a few pixels, a chevron rotates, a checkbox and a radio transition. Sliding pieces use a spring
  easing. Under `prefers-reduced-motion: reduce`, the change is instant or a plain fade.
- **A selector is the native `<select>`**, wrapped in a design-system component whose size and context are
  props; never a custom dropdown or a component library's select. Where `appearance: base-select` is
  supported, the open list is drawn by the design system, always opens downward
  (`position-area: block-end`, `position-try-order: normal`, `position-try-fallbacks: none`), shows at most
  5 rows, and scrolls inside. All of it sits under `@supports (appearance: base-select)`, so a browser
  without support shows the operating system's list, still working.
- **The focus ring shows on the keyboard only** (`:focus-visible`) and is never clipped. An item touching
  the edge of a container with `overflow: hidden` or `auto` draws its ring inward (negative
  `outline-offset`) with the container's radius on the corners it touches.
- **Text never breaks the layout.** Long names, long words, and translated copy are tried: a line truncates
  with an ellipsis and its full text available, or wraps, by design, never by overflow.

## Accessibility

- **WCAG 2.2 AA.** Semantic elements first (a button is a `<button>`, a link a link); names, roles, and
  states exposed; meaningful images with text alternatives; state never told by color alone; contrast
  verified for text and controls.
- **The keyboard reaches everything**, in a logical order, and leaves every component. A dialog moves focus
  in, traps it, and returns it to its trigger on close.
- **Meaningful updates and errors are announced** through the platform's accessibility APIs, so a user who
  cannot see the change can act on it.

## Neighbours

Colors, type, spacing, motion, and the component set come from the design system: when the project has
none, or a screen needs a value or a component it lacks, load `{{skill:design-system}}` with
{{capability:skill-tool}} and add it there first. When loading or interaction cost matters, load
`{{skill:performance-analysis}}` with {{capability:skill-tool}} and measure it. An app that must install
or work offline loads `{{skill:pwa}}`.
