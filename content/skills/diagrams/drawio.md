# draw.io

Everything here is this workflow's convention. A style the notation's standard demands is said to be so in
the notation's file. Every style was exported and looked at in draw.io 32.8.

## The file

A diagram is one `<topic>.drawio.svg`: a valid SVG with the diagram inside. GitHub, the docs site, and Zed's
preview render it, and draw.io desktop or the `hediet.vscode-drawio` extension in VS Code edits it. Zed has
no editor for it: its extension API has no webview.

1. Write the diagram as draw.io XML (`<mxfile>`) in the scratchpad, with `background="#ffffff"` on the
   `mxGraphModel`, `html=0` in every cell's style, and `whiteSpace=wrap` in every shape's.
2. Export it, clean it, and render the PNG to look at, with the commands below.
3. To change an existing diagram, take its XML from the `content` attribute of the `<svg>`, unescape it, and
   start from step 1. Never edit the SVG half by hand: draw.io drops it on opening.

## Export

`<drawio>` is `drawio` on Linux, `/Applications/draw.io.app/Contents/MacOS/draw.io` on macOS, and
`"C:\Program Files\draw.io\draw.io.exe"` on Windows. On a Linux machine with no display, `xvfb-run -a` goes
before it. Not on the machine → ask to install it: `winget install JGraph.Draw` on Windows, `brew install
--cask drawio` on macOS, and on Linux the distribution's `drawio` package or the AppImage from
`jgraph/drawio-desktop` releases.

```sh
<drawio> --export --embed-diagram --svg-theme light --output <topic>.drawio.svg <topic>.drawio
```

Without `--embed-diagram` the SVG can no longer be edited. Without `--svg-theme light` it follows the
reader's browser theme and turns black on a light page.

**Right after every export**, clean the file: draw.io still writes `light-dark()` in every color and a
transparent background, and Zed's preview, which renders SVG with resvg, resolves neither. The embedded
diagram is left as it is, so draw.io still opens the file. On macOS and Linux:

```sh
perl -0pi -e 's/light-dark\(((?:[^(),]|\([^()]*\))+),\s*(?:[^()]|\([^()]*\))*\)/$1/g; s/background: transparent; background-color: transparent;/background: #ffffff; background-color: #ffffff;/' <topic>.drawio.svg
```

On Windows, in PowerShell 7 (`pwsh`): Windows PowerShell 5.1 reads and writes the file in the system code
page and breaks every non-ASCII character in it.

```powershell
$svg = Get-Content -Raw <topic>.drawio.svg
$svg = $svg -replace 'light-dark\(((?:[^(),]|\([^()]*\))+),\s*(?:[^()]|\([^()]*\))*\)', '$1'
$svg = $svg -replace 'background: transparent; background-color: transparent;', 'background: #ffffff; background-color: #ffffff;'
Set-Content -NoNewline -Path <topic>.drawio.svg -Value $svg
```

**The check:** `grep -c 'light-dark(' <file>` prints `0`, and `grep -c mxfile <file>` does not. Then render
the SVG itself and open the image:

```sh
<drawio> --export --format png --scale 2 --output <scratchpad>/<topic>.png <topic>.drawio.svg
```

## Layout

- An arrow draw.io routes by itself crosses boxes and hides labels. Where that happens, fix its exit and
  entry (`exitX`, `exitY`, `entryX`, `entryY`) or add points to its geometry (`<Array as="points">`), which
  need `edgeStyle=orthogonalEdgeStyle`.
- A label over a line has `labelBackgroundColor=#ffffff`.
- A legend is a small group at the bottom, with one sample of each shape, color, and line the diagram uses.

## Styles

Outside C4, shapes are monochrome: add `fillColor=#FFFFFF;strokeColor=#111827;fontColor=#111827;` to each
shape, and `strokeColor=#111827;` to each line, unless the row sets its own. A style not listed is exported
alone and looked at before it is used.

### BPMN

| Element | Style |
| --- | --- |
| Pool with a process | `swimlane;horizontal=0;startSize=30;fillColor=#E5E7EB;swimlaneFillColor=#FFFFFF;collapsible=0;` |
| Closed pool | `rounded=0;fillColor=#F3F4F6;strokeWidth=1.5;` |
| Lane | `swimlane;horizontal=0;startSize=38;swimlaneLine=0;swimlaneFillColor=#FFFFFF;collapsible=0;` |
| Task | `shape=mxgraph.bpmn.task;rectStyle=rounded;size=6;taskMarker=<marker>;` |
| Collapsed subprocess | the task, with `isLoopSub=1;` and no `taskMarker` |
| Call activity | the collapsed subprocess, with `bpmnShapeType=call;` |
| Event | `shape=mxgraph.bpmn.event;outline=<position>;symbol=<type>;verticalLabelPosition=bottom;verticalAlign=top;` |
| Exclusive or parallel gateway | `shape=mxgraph.bpmn.gateway2;gwType=<exclusive or parallel>;` |
| Inclusive gateway | `shape=mxgraph.bpmn.gateway2;gwType=none;outline=end;symbol=general;` |
| Event-based gateway | `shape=mxgraph.bpmn.shape;perimeter=rhombusPerimeter;background=gateway;outline=catching;symbol=multiple;` |
| Annotation | `shape=mxgraph.flowchart.annotation_1;align=left;spacingLeft=8;` |
| Sequence flow | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=block;endFill=1;` |
| Message flow | `edgeStyle=orthogonalEdgeStyle;rounded=0;dashed=1;dashPattern=6 4;startArrow=oval;startFill=0;endArrow=block;endFill=0;` |
| Association | `dashed=1;dashPattern=1 3;endArrow=none;` |

- `<marker>`: `user`, `service`, `send`, `receive`, `manual`, `businessRule`, `script`.
- `<position>`: `standard` (start), `catching`, `throwing`, `boundInt`, `boundNonint`, `end`.
- `<type>`: `general` (none), `message`, `timer`, `error`, `escalation`, `signal`, `conditional`, `link`,
  `cancel`, `compensation`, `multiple`, `parallelMultiple`, `terminate`.
- A gateway's question sits outside it, with `verticalLabelPosition=bottom;verticalAlign=top;`. The initial
  and final states of UML have no label.
- `gwType=inclusive` draws an empty diamond, and `subProcess=1` draws no `+`.
- A lane and what it holds are children of the pool. A message flow is a child of the root layer
  (`parent="1"`).

### C4

| Element | Style |
| --- | --- |
| Person | `rounded=1;arcSize=30;fillColor=#08427B;strokeColor=#052E56;fontColor=#FFFFFF;` |
| Our system, container, or component | `rounded=1;arcSize=6;fillColor=#1168BD;strokeColor=#0B4884;fontColor=#FFFFFF;` |
| Our data store | `shape=cylinder3;size=8;boundedLbl=1;fillColor=#1168BD;strokeColor=#0B4884;fontColor=#FFFFFF;` |
| Someone else's system | `rounded=1;arcSize=6;fillColor=#6B7280;strokeColor=#4B5563;fontColor=#FFFFFF;` |
| Not built yet, ours | `rounded=1;arcSize=6;dashed=1;strokeWidth=2;fillColor=#FFFFFF;strokeColor=#1168BD;fontColor=#1168BD;` |
| Boundary of a system or a container | `rounded=0;fillColor=none;strokeColor=#111827;strokeWidth=1.5;verticalAlign=top;align=left;spacingLeft=8;` |
| Deployment node | `rounded=0;fillColor=#FFFFFF;strokeColor=#6B7280;verticalAlign=top;align=left;spacingLeft=8;` |
| Relation | `rounded=0;endArrow=block;endFill=1;strokeColor=#334155;jumpStyle=arc;` |

### UML

| Element | Style |
| --- | --- |
| Lifeline | `shape=umlLifeline;perimeter=lifelinePerimeter;size=40;container=0;` |
| Fragment | `shape=umlFrame;width=44;height=22;fillColor=none;` |
| Synchronous message | `endArrow=block;endFill=1;` |
| Asynchronous message | `endArrow=open;endFill=0;` |
| Reply | `dashed=1;endArrow=open;endFill=0;` |
| State | `rounded=1;arcSize=30;` |
| Initial state | `ellipse;fillColor=#111827;` |
| Final state | `ellipse;shape=endState;fillColor=#111827;` |
| Transition | `endArrow=open;endFill=0;` |
| Class | `swimlane;fontStyle=1;startSize=26;collapsible=0;swimlaneFillColor=#FFFFFF;` |
| Association | `endArrow=none;`, or `endArrow=open;endFill=0;` at an end it can be followed to |
| Generalization | `endArrow=block;endFill=0;endSize=12;` |
| Composition | `startArrow=diamondThin;startFill=1;startSize=14;endArrow=none;` |
| Aggregation | `startArrow=diamondThin;startFill=0;startSize=14;endArrow=none;` |

### Chen

| Element | Style |
| --- | --- |
| Entity | `rounded=0;` |
| Weak entity | `shape=ext;double=1;rounded=0;` |
| Relationship | `rhombus;` |
| Identifying relationship | `rhombus;double=1;` |
| Attribute | `ellipse;` |
| Key attribute | `ellipse;fontStyle=4;` |
| Multivalued attribute | `ellipse;shape=doubleEllipse;` |
| Derived attribute | `ellipse;dashed=1;` |
| Partial participation, and the line to an attribute | `edgeStyle=none;endArrow=none;` |
| Total participation | `edgeStyle=none;shape=link;width=4;endArrow=none;` |

The cardinality is its own text cell next to the entity, so it never sits on the double line.

### Crow's foot

| Element | Style |
| --- | --- |
| Table | `swimlane;startSize=28;collapsible=0;fontStyle=1;fillColor=#E5E7EB;swimlaneFillColor=#FFFFFF;` |
| Columns | `text;align=left;verticalAlign=top;fontFamily=Courier New;` |
| Relation | `edgeStyle=orthogonalEdgeStyle;rounded=0;startFill=0;endFill=0;startSize=14;endSize=14;` |

`startArrow` and `endArrow` take the end: `ERmandOne` (exactly one), `ERzeroToOne`, `ERzeroToMany`,
`ERoneToMany`.

### User flow

| Element | Style |
| --- | --- |
| Screen | `shape=image;aspect=fixed;imageBorder=#111827;verticalLabelPosition=bottom;verticalAlign=top;image=data:image/png,<base64>;` |
| Screen not designed yet | `rounded=0;dashed=1;` |
| Choice | `rhombus;` |
| Arrow | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=block;endFill=1;` |

The image goes inside the file, so it shows on every renderer. Its data has no `;base64`, which would end the
style there.

### Service blueprint

| Element | Style |
| --- | --- |
| Row | `swimlane;horizontal=0;startSize=120;swimlaneFillColor=#FFFFFF;strokeColor=none;collapsible=0;` |
| Step | `rounded=0;` |
| Line between rows | `dashed=1;strokeWidth=2;endArrow=none;`, with its name at the right end |
| Link | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=block;endFill=1;` |
