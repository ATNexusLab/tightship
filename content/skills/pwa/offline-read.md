# Level 2: offline reading

## What is cached, and how

The service worker precaches the app shell (the HTML, scripts, styles, fonts, and icons of the build, with
their revision hashes) and uses one strategy per kind of request:

| Request | Strategy | Why |
| --- | --- | --- |
| Build assets with a hash in the name | precache, or cache first | they never change under the same name |
| Pages (navigations) | network first, with a timeout of about 3 s, falling back to the cache and then to the offline page | the user sees fresh content when online |
| API reads the user needs offline | stale while revalidate, with an expiration (entries and age) | instant from the cache, refreshed behind |
| Images and fonts from elsewhere | cache first, with an expiration and `cacheableResponse` for opaque responses | they rarely change |
| Mutations (`POST`, `PUT`, `DELETE`) and authentication | never cached | a cached write or a cached session is a bug |

- **Private data is cached only for the user who owns it**, and every cache with it is cleared on logout.
- **An offline page** is precached and shown for any navigation that has no cached copy: it says the app is
  offline, lists what can still be opened, and retries when the network returns.
- **The screen says when it is offline** (`online` and `offline` events), and marks data shown from the
  cache with its age when the age matters.

## Updates

A new deploy must reach the user without trapping them on the old version:

- **The new service worker waits** while the old one controls open tabs. The app listens for it and shows a
  message, "A new version is available", with an action that tells the worker to `skipWaiting` and then
  reloads. It never reloads by itself in the middle of the user's work.
- **The tool's update registration is used** (`registerSW` in `vite-plugin-pwa`, `SwUpdate` in Angular,
  Serwist's equivalent) and checks for an update when the app comes back to the foreground.
- **Old caches are removed** when the new worker activates (the tools do this for precaches; a runtime
  cache with a version in its name is deleted by name).

## Storage

- **Storage can be evicted.** The app asks for `navigator.storage.persist()` after the user shows they rely
  on offline use, and handles a cache miss as normal, never as an error.
- **Large data does not go in the Cache API** by hand: what the app queries goes to IndexedDB (level 3).
