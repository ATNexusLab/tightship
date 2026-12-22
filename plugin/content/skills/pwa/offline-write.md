# Level 3: offline writing

The user creates and edits without a network, and every change reaches the server once, in order, when
the network returns. This is a data design, not a cache setting: decide it with the server's API.

## The local store

- **Data the user edits lives in IndexedDB**, through a small library (`idb`, Dexie) rather than the raw
  API; `localStorage` is synchronous, small, and strings only.
- **The screen reads from the local store first**, so it is the same with and without a network, and the
  store is refreshed from the server when online.
- **Each record has an id made on the client** (a UUID v7), so a record created offline keeps its id on the
  server and nothing has to be remapped.

## The outbox

- **Each change goes to an outbox** (a store of pending operations, in order) in the same local transaction
  that changes the data, and the screen shows it as pending.
- **The outbox is sent when the network returns** and when the app opens. Background Sync, which sends it
  while the app is closed, exists only in Chromium browsers; it is an extra, never the only way.
- **Every operation is idempotent**: it carries an idempotency key that the server stores, so a retry after
  a lost response never applies a change twice.
- **A failure is kept and shown**: an operation the server refuses (validation, permission) stays visible
  with its reason and an action to fix or discard it; a network failure is retried with backoff.

## Conflicts

Two devices, or a device and the server, can change the same record while one is offline. Choose the rule
per kind of data with the adopter, and write it down:

- **last write wins**, by the server's clock, for data where losing an edit costs little;
- **per field**, merging changes to different fields of the same record;
- **ask the user**, showing both versions, for data where an edit must never be lost;
- **append only**, for data that is a log of events, which never conflicts.

The server checks a version number or an `updated_at` sent with each change to detect the conflict; the
client never decides it alone.
