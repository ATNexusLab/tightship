# Level 4: push notifications

## Before asking

- **Permission is asked after a user action** that makes the value clear ("Notify me when my order
  ships"), never on page load. The browser's prompt shows only after the app's own explanation, and a
  refusal is respected: the app does not ask again unless the user turns it on in its settings.
- **On iPhone and iPad, push works only in an app added to the home screen** (iOS 16.4 or later), and the
  permission must be asked from a tap. In Safari's tab, the app shows the install guide of level 1 instead.

## The pieces

- **VAPID keys**: a key pair generated once; the public key goes to the client, the private key stays in
  the server's secret store and never in the repository.
- **The subscription**: the client calls `pushManager.subscribe` with `userVisibleOnly: true` and the public
  key, and sends the subscription to the server, tied to the user and the device. A subscription that
  returns `404` or `410` when sent to is deleted.
- **The sending**: the server sends through the Web Push protocol with a maintained library (`web-push` in
  Node), from a background job, never in the request that triggered it.
- **The service worker** shows the notification on `push` with a title, a body, an icon, and a `tag` that
  replaces an older notification of the same subject, and on `notificationclick` focuses an open window or
  opens the URL in the payload.

## What a notification says

Each one is about the user, can be acted on, and opens the screen it talks about. The user chooses the
kinds of notifications in the app's settings, and each kind can be turned off on its own.
