+++
name = "share"
description = "Turn presentation docs into a PDF, Word document, or slides cut for one recipient"
argument-hint = "[recipient, subject, format]"
invocation = "user"
+++

Turn presentation docs into one file to send, for: {{capability:arguments}}

This command reads the repository's presentation docs, cuts them for one recipient, waits for approval of
the text, and writes the file into `exports/` through `tightship docs export`. It never changes pages under
`presentation/` and never sends the file to anyone.

## 1. Check the docs and inputs

1. Resolve the paths of `presentation/` and `assets/templates/` from `folders` in `docs/README.md` (load
   `{{skill:project-docs}}` with {{capability:skill-tool}} and read its `folder-names.md` when needed).
2. If the presentation folder does not exist or holds no pages, tell the adopter, word for word, in the
   chat's language: "This repository has no presentation docs. Run the docs command with `presentation` to
   write them." and stop.
3. Gather the three inputs from {{capability:arguments}}, asking for each missing one a question at a time:
   - **Recipient:** who will read the file (decides the cut and tone).
   - **Subject:** what the file covers (decides which pages enter).
   - **Format:** `pdf`, `docx` (Word), or `pptx` (slides).
4. Look for matching templates in `docs/assets/templates/` (`.typ` for PDF, `.docx` for Word, `.pptx` for
   slides). One match is used automatically; if more than one matches, ask which one to use.

## 2. Draft the cut and wait for approval

1. Read the presentation pages that answer the request and pick what fits the recipient (lay reader pages
   carry no technology names; the technical sheet serves an outside engineer).
2. Write the cut in the presentation docs' language, adding no fact the pages do not hold unless the adopter
   supplies it in the session. For slides, structure the draft with `#` for title or section slides and `##`
   for content slides of title, short bullet topics, and image.
3. If the request needs a fact none of the presentation pages holds, name the missing fact and the page that
   should hold it. Wait for the adopter to choose between completing that page first (stop without writing),
   supplying the fact for this export, or sending without it.
4. Pass the drafted text through `{{skill:prose-editing}}` (loaded with {{capability:skill-tool}}).
5. Show the full text in the chat. Generate no file until the adopter approves it.

## 3. Prepare images and check `exports/`

1. Build the output path `exports/<YYYY-MM-DD>-<recipient>-<subject>.<ext>`, with today's date and the
   recipient and subject folded to lowercase ASCII words joined by `-`.
2. Run `git check-ignore -q exports/`. If `exports/` is not ignored, tell the adopter and wait for
   confirmation to add `exports/` to `.gitignore` first or to write without changing `.gitignore`.
3. If the target file already exists in `exports/`, ask the adopter to confirm before replacing it.
4. Create a temporary working folder outside the repository for the approved Markdown and any rasterized
   diagrams. Never write temporary files inside `docs/presentation/` or `exports/`.
5. Check every image the approved text embeds:
   - For any `.drawio.svg` diagram (in PDF, Word, or slides), verify that draw.io is installed (`drawio` on
     Linux, `/Applications/draw.io.app/Contents/MacOS/draw.io` on macOS,
     `"C:\Program Files\draw.io\draw.io.exe"` on Windows). If missing, tell the adopter, word for word, in
     the chat's language: "draw.io is not installed, and \<format\> needs it. Install it with `\<command\>`
     and run the command again." (using the OS command from `{{skill:diagrams}}`'s `drawio.md`) and write
     nothing. Otherwise export each `.drawio.svg` to PNG in the temporary folder with
     `<drawio> --export --format png --scale 2 --output <tmp>/<name>.png <source>` and point the temporary
     Markdown at that PNG.
   - For any plain non-draw.io `.svg` embedded in Word or slides, rasterize it to PNG in the temporary folder
     with `rsvg-convert`; if missing, stop with the same missing-program sentence and write nothing. Plain
     SVGs pass straight to PDF.
   - Point every other image with a relative path at its absolute path, resolved from the page that
     embeds it. The export reads images relative to the temporary Markdown's folder, where they do not
     exist.

## 4. Generate and check every page

1. Run `tightship docs export`:

   ```sh
   tightship docs export \
     --format <pdf|docx|pptx> \
     --input <tmp>/cut.md \
     --output exports/<YYYY-MM-DD>-<recipient>-<subject>.<ext> \
     [--template <template-path>] \
     [--title "<title>"] \
     [--date <YYYY-MM-DD>] \
     [--lang <language-code>] \
     [--preview-dir <tmp>/pages]
   ```

   Pass `--preview-dir <tmp>/pages` for PDF so the binary renders each page as `page-01.png`, `page-02.png`,
   and so on.
2. Check the result before handing it over:
   - **PDF:** open every PNG in `<tmp>/pages` and check layout, text, tables, headers, and diagrams. Fix any
     layout problem in the temporary Markdown and re-run until every page reads cleanly.
   - **Word and slides:** if LibreOffice (`soffice --headless --convert-to pdf`) or Microsoft Office
     (Word/PowerPoint COM export on Windows) and `pdftoppm -png` are installed, convert the generated file to
     page PNGs in `<tmp>/pages` and open every page to verify the template's header, fonts, colors, and
     images. If no local renderer is installed, verify the generated package's structure (embedded media
     entries and slide or document text) and tell the adopter to open the file in Word, PowerPoint, or
     LibreOffice to inspect the visual layout.
3. Remove the temporary folder, confirm `docs/presentation/` is unchanged, and report the path written in
   `exports/`.
