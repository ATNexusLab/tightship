# HTML, CSS, and JavaScript without a framework

Read when the project renders pages with no UI framework: static HTML, a server that renders templates,
or an Astro page with no framework islands. The references are
[MDN](https://developer.mozilla.org/en-US/docs/Web/HTML) and the
[HTML standard](https://html.spec.whatwg.org/multipage/).

## Elements before scripts

- **The platform's element does the job before any script**: `<button>` for an action, `<a href>` for
  navigation, `<dialog>` opened with `showModal()` for a modal (it traps focus, closes on Esc, and makes the
  page behind it inert), the `popover` attribute for a menu or a tooltip, `<details>` for a disclosure,
  `<select>` for a choice. A `<div>` with a click handler is never a control.
- **A `<button>` inside a form declares its `type`.** Its default is `submit`, so a button that only opens
  or toggles something is `type="button"`.
- **Every field has a `<label for>`**, related fields share a `<fieldset>` with a `<legend>`, and the
  field's rules are attributes (`required`, `min`, `pattern`, `type`). Custom messages go through
  `setCustomValidity()`, and the form shows its errors next to each field.
- **The page works before its script runs.** Links navigate and forms submit to the server; the script
  improves what is already there.

## Scripts

- **Scripts are modules** (`<script type="module">`), which load without blocking the page.
- **User content is written with `textContent`**, never `innerHTML`. Markup built from data uses
  `document.createElement` or a `<template>` cloned and filled.
- **One listener on a container handles its many children** (event delegation), and listeners added for a
  view are removed with an `AbortController` signal when the view goes away.
- **State a user would share lives in the URL** (`URLSearchParams`, `history.pushState`) and is read back
  on load.
- **Showing and hiding uses the `hidden` attribute** or a class, never inline styles scattered across the
  script.
