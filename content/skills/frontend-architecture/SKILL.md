+++
name = "frontend-architecture"
description = "Use when structuring or reviewing interface code. Covers component boundaries, state, data, rendering, interaction, accessibility, and verification across platforms and frameworks."
+++

# Frontend Architecture

Use the project's architecture and design system. Read the screen's requirements and nearby code before
changing component boundaries, rendering, or navigation. When the project leaves a choice open, use the
simplest approach that meets the user's needs and fits the platform.

## Components and state

- Give each component a clear responsibility and a small interface. Keep shared behavior in cohesive
  units when it needs independent testing or has real callers.
- Give each state value one source of truth. Keep it with the owner that controls its lifetime, derive
  values when possible, and define how updates affect any relevant cache.
- Preserve navigation and restoration when users rely on them. On the web, verify reload, deep links,
  sharing, and back and forward for views that should support them. Use the platform's equivalents
  elsewhere.

## Data and rendering

- Choose where data is loaded and where the interface renders from the product's needs. Consider first
  paint, interactivity, offline use, freshness, and the cost of moving data or computation. Follow the
  existing rendering model when it meets those needs.
- Identify request dependencies. Run independent work concurrently if it improves the experience and
  keep work that depends on an earlier result in order. Include every input that changes a cached
  response in its cache identity and refresh affected data after a mutation.
- Account for stale responses and cancellation when requests can overlap. If a mutation updates the UI
  optimistically, reconcile the result or restore the previous state on failure.
- Enforce permissions and validate data at the trusted boundary. Keep credentials out of client code
  and treat data crossing a boundary as input, including values used in markup, links, or navigation.

## Interaction and feedback

- Use the project's components, visual language, and copy conventions. Keep primary actions easy to
  identify, related controls consistent, and layouts usable at the sizes and input modes the product
  supports.
- Show the states a user can encounter, such as loading, empty results, errors, and incomplete data.
  Keep unaffected areas usable during a local failure and minimize disruptive layout shifts.
- Say what happened in language users understand and offer a recovery action when one is available.
  Put field errors near their controls and use a summary when it helps users find multiple errors.
  Keep technical diagnostics where maintainers can use them without exposing sensitive details.
- Validate at a point that helps the user act. Preserve what they entered when a submission fails,
  make pending submissions clear, and prevent duplicate effects.

## Accessibility

- Meet **WCAG AA**. Use semantic controls and the platform's accessibility APIs to expose names,
  roles, and states. Provide text alternatives for meaningful images and convey state through more
  than color. Verify contrast for text and interactive elements.
- Support keyboard navigation with visible focus and a logical order. Keep a way to leave every
  component, move focus when a dialog opens, and restore it on close.
- Announce meaningful updates and errors through the platform's accessibility APIs so users can
  respond without having to see the change.

## Verification

- Exercise the real interface on its supported surfaces. Check the common path, recovery from a failed
  action, layout at relevant sizes, and WCAG AA coverage. Verify keyboard and assistive technology
  behavior in addition to automated checks.
- Verify data changes at the boundary they affect using fixtures or a test environment. Use
  {{skill:performance-analysis}} to measure changes to loading and interaction when their cost matters.
