# Pass 3 — Frontend

How the contract becomes a screen, and where state legitimately lives.

1. **Routing and rendering model.** File- or config-based routes, which parts render on the server versus
   the client, and where that boundary is drawn. Getting this wrong invalidates everything below it.
2. **Where data enters the UI.** Fetch/query layer, cache, revalidation strategy, mutations. Whether
   components fetch for themselves or receive data from a route-level loader.
3. **State ownership.** Sort every piece into: server cache (remote data), URL (shareable view state),
   form state, local component state, global client state. Most frontend architecture damage is remote
   data copied into global state.
4. **Component boundaries.** What is a page, a feature, a shared primitive. Where the design system or
   styling convention lives and how a new component is expected to be composed.
5. **Where the contract's types come from.** Generated from the backend schema, hand-written, or
   duplicated? A hand-copied type is a drift source — note it.
6. **The user-facing invariants.** Loading and empty states, error surfaces, permission-driven rendering,
   and which of these are enforced by a shared shell versus reimplemented per screen.

**Hand off:** the render/state model, the component placement rule, and how the contract is consumed.
