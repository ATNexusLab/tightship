# A new screen

Read when a screen is created or redesigned: before its plan, and again when it is built. A field, a text, or
a fix on a screen that exists skips this file.

Load `{{skill:design-system}}` with {{capability:skill-tool}} and read its `generic-look.md`, which both
halves below use. A project with no design system gets one first, by its `new-look.md`; the first screen is
then the one its draft shows, and one choice covers both.

## Before the code

1. **Say what the screen is for**: who opens it, at what moment, and to do what. On a redesign, first open the
   current screen in the running app, signed in as that person, with example data when there is no real one.
   Then list its content by importance: what the eye must reach first, what comes next, and what can wait, be
   summed up, or leave.
2. **Plan two or three arrangements** that differ in structure, not in detail: what opens the screen, how it
   is divided, and what is behind a tap. In each one, a region holds one subject and is told apart from the
   next at a glance, nothing appears twice, and an action repeated on every row is questioned. Color, type,
   and shape come from the design system: a screen does not invent a look of its own.
3. **Drop what does not hold on a phone.** With the real content at phone width, an arrangement is out when
   it leaves holes, sets pieces of uneven height side by side, or puts something the person came for, or
   something new to them, below a long scroll. Plan another in its place; two good ones are enough.
4. **Review each one** by the comparison of `generic-look.md`, and replace what would be the same in any
   product.
5. **Draw all of them in one HTML draft**, by the rules below.
6. **Ask which one.** The draft goes with the plan of the delivery, and the answer covers both. The user picks
   one or mixes parts of several; a mix is drawn and shown again. An answer that names none, such as "ok", is
   met with the question of which one. The code waits for the choice.

### The draft

- **It opens on one arrangement, at its real size**, never on a board of small screens side by side. Tabs
  switch the arrangement, phone and desktop width, light and dark when the product has both, and the states.
- **It explains itself.** Above the screen, one sentence says which screen it is, who uses it, and for
  what, in the words of a person who has never seen the project, and one line says what is different in
  this arrangement.
- **It shows the whole screen**, with the header, the navigation, and the brand around it. A block of content
  on its own does not say which product or which screen it is.
- **It uses the project's real tokens, its components, and real content**, and stays out of git.
- **It is looked at before it is shown**, each arrangement at the widths of [`verification.md`](verification.md)
  and at 1200 px, a common laptop window. A squeezed column, a title broken into many short lines, or a hole
  is fixed first: the user judges the arrangement, not its defects.

The message that carries it says, for each arrangement, what it gives and what it costs, and which one you
recommend. It also lists each part the review replaced for being generic, with what took its place, or says
that nothing was, and, on a redesign, everything the current screen has that an arrangement moves or drops.

## After the build

Critique the screenshots that [`verification.md`](verification.md) takes. It finds what is broken; this finds
what is weak.

- **Against the arrangement the user chose**: order, weight, alignment, spacing, color, and type. A
  difference is a defect, fixed until the screen matches. When the draft cannot be met, stop and ask the
  user, with the reason.
- **Beyond the draft**: whether the eye reaches the main thing first, what can be taken out with nothing
  lost, and which signs of `generic-look.md` came in during the build. List these remarks, fix them in one
  round, and take new screenshots to confirm. What is still left goes in the report, one line each, for the
  user to decide.

**With no browser to take them**, critique the code against the draft: the order of the blocks, values
outside the tokens, decoration, and the signs. Harmony, visual weight, and alignment need the rendered
screen, so the report says that it was not seen and lists them as not checked.
