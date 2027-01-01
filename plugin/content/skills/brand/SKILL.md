+++
name = "brand"
description = "Use when defining or reworking a brand: positioning, audience, personality, voice, and visual identity, before a design system."
+++

# Brand

A brand decides what the product is, for whom, against what, and how it sounds and looks. Everything the
design system and the screens do follows from it, so it is decided first. Most people cannot answer "what
is your positioning?", but they can say who buys, what that customer uses today, and why they would switch.
This skill asks only for those facts, researches the rest, and offers finished directions to choose from.

**Scope.** This skill decides the positioning, the personality, the voice, and the direction of the visual
identity. Turning the chosen identity into tokens and components is `{{skill:design-system}}`. Where the
brand docs live is `{{skill:project-docs}}`; UI copy written later follows the voice set here and passes
through `{{skill:prose-editing}}`.

## 1. The interview

Ask one question per turn, each with an example answer, and only for facts the adopter has:

1. What the product does, in a sentence, and what it does not do.
2. Who the best customer is: one specific kind of person or company, the situation they are in when they
   look for it, and the language they speak.
3. What that customer uses today instead: a competitor, a spreadsheet, a person they pay, or nothing.
4. What the product has that those alternatives do not, and what the customer gains from it.
5. What already exists and stays: a name, a logo, colors, a domain, a mandatory rule (a government
   identity, a franchise guide).
6. Brands the adopter admires and brands they would hate to look like, in any sector.
7. Where the brand will appear first: an app, a site, social media, packaging, print.

An answer that leaves room for two readings gets one follow-up. An answer the adopter does not know is
recorded as unknown, and the research fills it.

## 2. The research

Before proposing anything, research the category on the web:

- **The alternatives**: 5 to 10 products or services the customer would compare, with how each one
  describes itself, its price level, and what its customers praise and complain about in reviews.
- **The category's visual conventions**: the colors, type, imagery, and tone most players share. A brand
  matches the conventions that signal trust in the category and breaks the ones that make everyone look
  alike.
- **The audience**: how the customer talks about the problem (reviews, forums, social posts), which becomes
  the voice's vocabulary.

Cite each source. The research is summarized for the adopter in one message before the directions.

## 3. Positioning

Build the positioning with the method in [`positioning.md`](positioning.md): the alternatives, the unique
attributes, the value, the best customers, and the market category, closed in one positioning statement.

## 4. The directions

Propose 2 or 3 complete directions that differ in angle, not in shade. Each direction has everything in
[`identity.md`](identity.md): its positioning angle, personality, voice with sample copy, palette, type,
shape and motion, imagery, and a wordmark. Each is also shown applied: one HTML page per direction that
the adopter opens in a browser, with the first screen of the product's main page, a card, a form with an
error, and a button in each state, at phone and desktop width. The pages are drafts and stay out of git.

The adopter chooses one, or mixes parts of several. A mix is checked for coherence, shown again as one
page, and confirmed.

## 5. The brand book

Once the direction is chosen, write the brand docs to `docs/product/design/brand/`, in the docs language:

- `README.md`: the positioning statement, the customer, the personality, and the voice, with the do and
  don't examples;
- the identity: palette with roles, type with its uses, shape, motion character, imagery, iconography, and
  logo usage (clear space, minimum size, versions for light and dark, what never to do);
- the assets: the wordmark and its variants as SVG, the favicon, and a social preview image.

Then load `{{skill:design-system}}` with {{capability:skill-tool}} to turn the identity into tokens and
components.

## Not looking generic

A direction fails when it could belong to any product. Each one names its single memorable idea: a color
nobody in the category uses, a typeface with a voice, a way of drawing, a tone of writing. Before showing the
directions, load `{{skill:design-system}}` with {{capability:skill-tool}}, compare each one with its
`generic-look.md`, and replace what matches. A rocket or a lightbulb as the logo fails too.
