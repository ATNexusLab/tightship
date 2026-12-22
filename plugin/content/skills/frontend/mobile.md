# Mobile and responsive layout

Read before writing a screen's layout. Most mobile bugs come from a layout designed at desktop width and
squeezed, from viewport units that ignore the browser's own bars, and from the on-screen keyboard. The
screen is written at phone width first and grows with `min-width` queries.

## Viewport and height

- **The page declares the viewport**: `<meta name="viewport" content="width=device-width,
  initial-scale=1, viewport-fit=cover">`. Never `maximum-scale=1` or `user-scalable=no`: blocking zoom
  fails WCAG 2.2 (1.4.4) and fixes nothing.
- **`100vh` is never a screen's height.** On a phone it counts the area under the browser's address bar,
  and the bottom of the screen hides behind it. Use `100dvh` for something that follows the bars as they
  show and hide, `100svh` for a block that must fit with the bars shown (a hero, a full-screen step), and
  `min-height`, not `height`, so content longer than the screen still scrolls.
- **The notch and the home indicator are respected.** With `viewport-fit=cover`, a fixed header, a bottom
  bar, and any edge-to-edge control pad themselves with `env(safe-area-inset-top)`,
  `env(safe-area-inset-bottom)`, and the left and right insets in landscape, added to their own padding with
  `max()` or `calc()`.
- **Nothing scrolls sideways.** No element is wider than the screen at 360 px: a table, a code block, or a
  wide chart scrolls inside its own container; media has `max-width: 100%`; a long word or URL breaks with
  `overflow-wrap: anywhere`. Never hide a horizontal overflow on `body` to mask it: find the element.

## Layout

- **Content decides the breakpoints**, not device names: a layout changes where its content stops reading
  well. Prefer container queries for a component that sits in places of different widths, and `clamp()`
  for type and spacing that grow smoothly between two sizes.
- **Grids collapse on purpose.** A form of two columns becomes one; label and field stack with the label
  above; a pair of short fields (city and state, start and end) may stay side by side when both fit at
  360 px. A sidebar becomes a drawer or a bottom bar, never a squeezed column.
- **Tables have a phone form.** A data table either scrolls horizontally inside its container with its first
  column pinned, or becomes a list of cards that keep the column names as labels. The choice depends on
  whether the user compares rows (scroll) or reads one record at a time (cards).
- **Dialogs become sheets.** At phone width a dialog fills the width and rises from the bottom, with its
  actions reachable by the thumb and its body scrolling inside it, never the page behind.
- **The primary action is reachable.** On a long form or a checkout, the main action stays visible in a
  bottom bar (with the bottom safe-area inset) or at the end of the content, never only at the top.

## Touch

- **Every target is at least 44 × 44 px**, with at least 8 px between targets. A small icon keeps its size
  and grows its hit area with padding or a pseudo-element.
- **Hover is never the only way in.** Anything a hover reveals (actions on a row, a tooltip with needed
  information, a submenu) is reachable by a tap. Hover styles sit under `@media (hover: hover) and
  (pointer: fine)`, so a tap does not leave a control stuck in its hover state.
- **Gestures have a visible alternative**: a swipe to delete also has a button, a drag to reorder also has
  move actions (WCAG 2.2, 2.5.7).
- **The page does not fight the scroll.** A horizontal carousel uses `scroll-snap`; a modal or sheet stops
  the page behind it from scrolling with `overscroll-behavior: contain`; `touch-action` is set only on an
  element that handles its own gestures.

## Fields and the keyboard

- **Every field's text is at least 16 px.** Below that, iOS zooms the page on focus and does not zoom back.
- **Each field asks for the right keyboard and autofill**: `type` (`email`, `tel`, `url`, `number` only for
  quantities), `inputmode` (`numeric` for codes, card numbers, and ZIP codes, `decimal` for money),
  `autocomplete` with the standard token (`email`, `tel`, `postal-code`, `one-time-code`, `cc-number`,
  `name`, `street-address`), and `enterkeyhint`. `autocapitalize` and `spellcheck` are off for codes,
  emails, and user names.
- **The keyboard never hides the focused field or the action.** A bottom bar or a chat composer must stay
  above the keyboard. Android Chrome and Firefox resize the layout when the viewport declares
  `interactive-widget=resizes-content`; Safari ignores that keyword, so on iOS a fixed bottom element is
  positioned from `window.visualViewport` (its `height` and `offsetTop`, updated on its `resize` and
  `scroll` events). Check it on both systems.

## Images and media

- **Images are responsive and sized.** `srcset` and `sizes` (or the framework's image component) serve the
  phone a phone-sized file; `width` and `height`, or `aspect-ratio`, reserve the box so nothing jumps; a
  below-the-fold image has `loading="lazy"`, and the main image of the first screen never does.
- **Video does not take over.** An inline video has `playsinline`; autoplay only muted; a background video
  is skipped under `prefers-reduced-motion` and on `Save-Data`.

## Print

A printed page uses `@page` margins and flexible widths, never a fixed sheet in millimetres: a phone
browser adds its own margins, and a fixed 210 × 297 mm sheet overflows onto a second page for every sheet.
