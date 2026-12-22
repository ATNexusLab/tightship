# Level 1: installable

## The manifest

A web app manifest (`manifest.webmanifest`, or the framework's file for it) linked from every page with
`<link rel="manifest">`, with:

- `id` and `start_url` (`/`, or the app's entry), and `scope`, so links outside the app open in the browser;
- `name` (up to 45 characters) and `short_name` (up to 12, shown under the icon);
- `display: "standalone"`; `theme_color` and `background_color` from the design system's tokens, the
  background matching the first screen so the splash does not flash;
- `icons`: 192 and 512 px PNGs with `"purpose": "any"`, and a 512 px with `"purpose": "maskable"` whose
  symbol sits inside the central 80 % circle, because Android crops it to a circle, a squircle, or a
  teardrop; a monochrome icon when the platform asks for one;
- `screenshots` (one narrow and one wide), which Android and desktop Chrome show in the richer install
  dialog; and `shortcuts` for the two or three main actions, when the product has them.

## iPhone and iPad

- **An `apple-touch-icon`** of 180 px, opaque, with no transparency, which iOS uses instead of the
  manifest's icons.
- **The safe areas are respected** in the standalone window, where there is no browser bar: the page
  declares `viewport-fit=cover` and pads fixed bars with `env(safe-area-inset-*)`.
- **The status bar** matches the first screen, with `theme_color` and the `apple-mobile-web-app-status-bar-style`
  meta tag when the design needs a translucent bar.

## The install prompt

- **Android and desktop Chromium** fire `beforeinstallprompt`. The app keeps the event and shows its own
  install button at a moment of value (after a first success, in the account menu), never on the first
  visit; the button calls `prompt()`, and disappears after `appinstalled`.
- **iPhone and iPad have no prompt.** Safari installs from Share → Add to Home Screen. The app detects iOS
  Safari outside standalone mode and shows a short, dismissible guide with those two steps, once, at the
  same kind of moment.
- **The app knows when it is installed** with `matchMedia('(display-mode: standalone)')`, and hides every
  install hint there.

## In the standalone window

There is no back button, no address bar, and no reload: every screen has its own way back, a link to share
uses the Web Share API (`navigator.share`) with a copy fallback, and a pull to refresh is not expected.
