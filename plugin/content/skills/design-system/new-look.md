# A new look

Read when creating a design system or reworking the look of one, before any token or component is written. A
token added to a look that exists skips this file.

## 1. The base

A look starts from the people who use the product and from what exists, never from a color the agent likes.
Before planning, look for:

- **The people who will use it**: their age, how formal the setting is, the device in their hands, and the
  products they open every day. The brand and the requirements usually say it; when neither does, ask. The
  tone comes from them, and the taste of who approves only chooses among the looks that suit them.
- **The brand** in `docs/product/design/brand/`, which decides everything it covers.
- **The colors, type, and logo already in use**: the docs site and its theme, a presentation, a site on the
  air, an earlier version, the systems of the same family or organization, and the standard a client or a law
  sets.
- **The taste of who approves**: the notes and instructions the session has, and the products the user named
  as references or as what to avoid.

**Look at the references, do not recall them.** Open real screens of three or more products those people
use, on their site or in their store listing, and write what the look takes from each. When one cannot be
opened, say so and use another, or ask for a screenshot. A reference shows patterns and the level of finish.
It never lends its personality: a playful app the user admires does not make a bank's customers want a
mascot.

Tell the user who the look is for, what was found, where, and which of it the look starts from. When two
sources disagree, or none is found, ask which one to follow, or for two or three products to look at,
before drawing anything.

## 2. The plan

Start from the base and from the product: what it does, who uses it and where, and what its world looks like
(its objects, its materials, its documents, its words). Then write, in a few lines each:

- **Color**: 4 to 6 named values, with the role of each, how much of a screen it covers, and the source it
  comes from, in light and in dark.
- **Type**: the family or families, what each one sets, and why this product and not another.
- **Shape and density**: corners, lines or shadows, and how much fits on a screen.
- **Layout**: how a typical screen is aligned and divided.
- **The memorable detail**: the one thing a person would remember. The boldness goes there, and everything
  around it stays quiet.

Compare the plan with [`generic-look.md`](generic-look.md) and replace what fails. A color, a face, or a shape
that comes from the base stays. Then take out one decoration: if the look loses nothing, it stays out.

## 3. The draft

Draw the look on a real screen of the product, by the rules of the draft in `{{skill:frontend}}`'s
`new-screen.md`, loaded with {{capability:skill-tool}}: the arrangements to choose from all wear this one
look. The draft also shows a form with an error and a button in each state, on a tab of their own. A
description in text does not replace it, because nobody can judge harmony from a list of values.

Choosing among brand directions is the work of `{{skill:brand}}`. What the user already chose there is drawn
and not asked again: name what is left to approve, or say that nothing is.

Tokens and components are written after the choice. A correction changes the draft, and the new draft is
shown.
