# Verifying a screen

Read before calling interface work done. Reading the code does not find an off-centre label, a misaligned
column, or a layout that breaks at phone width: only the rendered page does. Every screen the work created
or changed is opened, looked at, and measured.

## The tool

Use the browser the session can drive. With none, drive one from the terminal with Playwright, installed as
a development dependency of the project; if the project has no Playwright, ask before installing it. With
neither, say in the report that the screen was not verified in a browser, and what remains to check. A new or
redesigned screen still gets its critique from the code, as [`new-screen.md`](new-screen.md) sets.

The app runs the way it will ship: its dev server, or the built app when the bug can only appear there. A
phone check on a real iPhone runs over `https://` (the deployed preview or a tunnel), never a local
`http://` address: iOS turns off JavaScript's JIT on plain HTTP, and the page runs many times slower than it
will in production.

## The widths

Each screen is checked at 360, 390, 768, 1024, and 1440 px wide, in that order, with a screenshot of each,
and each screenshot is looked at before moving on. Landscape at 390 px is checked for a screen with a fixed
header or a bottom bar. A project that supports fewer widths says so in its `AGENTS.md`.

## The states

At phone width and at desktop width, each screen is seen in every state it can reach: loading, empty, with
data, with a long text in every field that shows user content, with an error, and with each dialog, sheet,
menu, and select open. A form is submitted once with errors and once successfully.

## The measurements

The eye misses a few pixels. Run this in the page at each width; it lists each problem with the element
that has it:

```js
(() => {
  const problems = [];
  const label = (el) => el.tagName.toLowerCase() + (el.id ? `#${el.id}` : '') +
    (el.className && typeof el.className === 'string' ? `.${el.className.trim().split(/\s+/).slice(0, 2).join('.')}` : '');
  const width = document.documentElement.clientWidth;
  for (const el of document.querySelectorAll('body *')) {
    const box = el.getBoundingClientRect();
    if (box.width && box.right > width + 1) problems.push(`overflows the screen by ${Math.round(box.right - width)}px: ${label(el)}`);
  }
  const controls = 'button, a[href], select, input:not([type=hidden]), textarea, [role=button], [role=tab], [role=checkbox], [role=radio], [role=switch]';
  for (const el of document.querySelectorAll(controls)) {
    const box = el.getBoundingClientRect();
    if (!box.width) continue;
    if (box.width < 44 || box.height < 44) problems.push(`touch target ${Math.round(box.width)}x${Math.round(box.height)}: ${label(el)}`);
    const range = document.createRange();
    range.selectNodeContents(el);
    const text = range.getBoundingClientRect();
    if (text.height && Math.abs((text.top + text.bottom) / 2 - (box.top + box.bottom) / 2) > 1) problems.push(`content off vertical centre by ${((text.top + text.bottom) / 2 - (box.top + box.bottom) / 2).toFixed(1)}px: ${label(el)}`);
  }
  for (const el of document.querySelectorAll('input, select, textarea')) {
    if (parseFloat(getComputedStyle(el).fontSize) < 16) problems.push(`field text under 16px (iOS zooms on focus): ${label(el)}`);
  }
  return problems.length ? problems : 'no problems found';
})();
```

A touch target smaller than 44 px is acceptable only inside a line of text. Beyond what the script checks:

- **The grid.** In each form and dialog, compare the `left` and `right` of every label and field of a
  column, and of every field of a pair, with `getBoundingClientRect()`: they match to the pixel.
- **The focus.** Tab through the screen from the top: every control shows its ring, no ring is clipped,
  the order follows the reading order, and each dialog returns focus to its trigger when it closes.
- **The motion.** Every control that changes state animates, and nothing moves with
  `prefers-reduced-motion: reduce` emulated.
- **The keyboard on a phone.** With a field of the bottom half focused, the field and the screen's action
  stay visible above the on-screen keyboard.

## The report

The report names each screen checked, the widths and states seen, what the measurements found, what was
fixed, and what could not be checked and why. For a new or redesigned screen, it also says how the screen
compares with the chosen arrangement and which remarks of the critique are left.
