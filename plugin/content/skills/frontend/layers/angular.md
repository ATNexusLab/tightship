# Angular

Written against Angular 22. Read when the project depends on `@angular/core`. The references are
[angular.dev](https://angular.dev/overview) and its
[style guide](https://angular.dev/style-guide).

## Structure

The [style guide](https://angular.dev/style-guide#project-structure) organizes by feature area and
advises against folders by type, such as `components/` or `services/`.

```text
src/
  main.ts
  styles.css
  app/
    app.ts
    app.config.ts
    app.routes.ts
    orders/
      orders.routes.ts        loaded with `loadChildren`
      order-api.ts            data access, and state several screens share
      order-list/             one folder per component
        order-list.ts
        order-list.html
        order-list.css
        order-list.spec.ts
      order-status/
    ui/button/                no subject of its own
```

- **A feature that grows splits into subfolders by theme**, and never into folders by type.
- **A file has the name of its class, in kebab-case**: `OrderList` lives in `order-list.ts`, with no
  `.component` or `.service` in the name. `helpers.ts`, `utils.ts`, and `common.ts` are too generic.
- **State is signals in the component that owns it**, or in an injectable class in the feature's folder
  when several components share it.
- **The docs name no folder for shared pieces.** `ui/` here is a theme like any other.

## Components

- **Components are standalone**, which is the default: new code adds no `NgModule`.
- **Inputs, outputs, and two-way bindings are functions**: `input()`, `input.required()`, `output()`,
  `model()`. Queries are `viewChild()` and `contentChild()`. New code adds no `@Input`, `@Output`, or
  `@ViewChild` decorator.
- **Dependencies come from `inject()`**, not from constructor parameters.
- **Templates use the built-in control flow** (`@if`, `@for`, `@switch`, `@defer`), never `*ngIf` or
  `*ngFor`. Every `@for` has a `track` on a stable id, and an `@empty` block when the list can be empty.
- **`@defer` loads a heavy block** (a chart, an editor, a map) when it enters the viewport or the user
  interacts, with a placeholder of its final size.

## State and change detection

- **State lives in signals.** New apps run without Zone.js, and components default to `OnPush` change
  detection: a value changed outside a signal (a field mutated in a `setTimeout`, an object changed in
  place) does not refresh the screen. Write through `set` and `update`, with a new object or array.
- **Derived values are `computed()`.** A derived value the user can also overwrite is `linkedSignal()`.
  `effect()` is for the outside world (the DOM, storage, a library), never to copy one signal into another.
- **Data is read with `httpResource()` or `resource()`**, which give the value, the loading state, and
  the error as signals and cancel the stale request when their input changes.
- **An Observable is turned into a signal with `toSignal()`** or read with the `async` pipe; a manual
  `subscribe` ends with `takeUntilDestroyed()`.

## Forms

New forms use Signal Forms; an existing form stays in the API it uses (reactive forms) until it is
rewritten. Template-driven forms are not used for new screens.

## Platform

- **Images use `NgOptimizedImage`** (`ngSrc`, with `width` and `height`, and `priority` on the main image
  of the first screen).
- **Accessible primitives come from the Angular CDK** (`@angular/cdk/a11y`, overlay, listbox) when the
  design system does not already provide the component.
