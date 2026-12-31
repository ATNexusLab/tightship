# Frontend

- **Load and interaction are two problems.** First paint / LCP is a network and critical-path problem.
  Interaction latency / INP is a main-thread problem. Same page, unrelated fixes — say which one is slow.
- **Measure on a mid-tier phone with a throttled network**, not your laptop on fibre. The gap is an
  order of magnitude; every decision made on the laptop number is a decision made on fiction.
- **The waterfall is the diagnosis.** Read it before touching code: requests chained that could have
  been parallel, render-blocking resources, a font that delays text, a redirect nobody knew about.
- **Layout shift is a performance bug with a visual symptom.** CLS above zero means the reserved space
  is wrong — the fix is the loading state occupying the final content's box (`{{skill:frontend}}`),
  not smoothing the movement.
- **Shipped is not the same as used.** Measure what parses and executes on the critical path, not total
  transfer size. Duplicated dependency, no code-splitting, a polyfill for browsers you don't support.
- **Render count is a number — get it before memoizing.** Memoization has a cost, and with unstable
  dependencies it is pure loss. Structure decisions live in `{{skill:frontend}}`; proving
  the need is here.
