# draw.io

Everything here is this workflow's convention. A style the notation's standard demands is said to be so in
the notation's file. Every style was exported and looked at in draw.io 32.8.

## The file

A diagram is one `<topic>.drawio.svg`: a valid SVG with the diagram inside. GitHub, GitLab, the docs site,
and Zed's preview render it, and draw.io desktop or the `hediet.vscode-drawio` extension in VS Code edits it.
Zed has no editor for it: its extension API has no webview.

1. Write the diagram as draw.io XML (`<mxfile>`) in the scratchpad, with `background="#ffffff"` on the
   `mxGraphModel` and `whiteSpace=wrap` in every shape's style. A cell has `html=0`, and a line break in its
   `value` is `&#xa;`, since a real one turns into a space. Only a shape with [two text levels](#text) has
   `html=1`.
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
<drawio> --export --embed-diagram --theme light --border 24 --output <topic>.drawio.svg <topic>.drawio
```

Without `--embed-diagram` the SVG can no longer be edited. Without `--theme light` it follows the
reader's browser theme and turns black on a light page.

**Right after every export**, clean the file: draw.io still writes `light-dark()` in every color, a
transparent background, and a warning, "Text is not SVG", at the bottom. Zed's preview, which renders SVG
with resvg, resolves neither of the first two and shows the warning. The embedded diagram is left as it
is, so draw.io still opens the file. On macOS and Linux:

```sh
perl -0pi -e 's/light-dark\(((?:[^(),]|\([^()]*\))+),\s*(?:[^()]|\([^()]*\))*\)/$1/g; s/background: transparent; background-color: transparent;/background: #ffffff; background-color: #ffffff;/; s/<switch><g requiredFeatures="[^"]*"\/><a [^>]*><text[^>]*>[^<]*<\/text><\/a><\/switch>(?=<\/svg>)//' <topic>.drawio.svg
```

On Windows, in PowerShell 7 (`pwsh`): Windows PowerShell 5.1 reads and writes the file in the system code
page and breaks every non-ASCII character in it.

```powershell
$svg = Get-Content -Raw <topic>.drawio.svg
$svg = $svg -replace 'light-dark\(((?:[^(),]|\([^()]*\))+),\s*(?:[^()]|\([^()]*\))*\)', '$1'
$svg = $svg -replace 'background: transparent; background-color: transparent;', 'background: #ffffff; background-color: #ffffff;'
$svg = $svg -replace '<switch><g requiredFeatures="[^"]*"/><a [^>]*><text[^>]*>[^<]*</text></a></switch>(?=</svg>)', ''
Set-Content -NoNewline -Path <topic>.drawio.svg -Value $svg
```

**The check:** `grep -cE 'light-dark\(|Text is not SVG' <file>` prints `0`, and `grep -c mxfile <file>`
does not. Then render the SVG itself and open the image:

```sh
<drawio> --export --format png --scale 2 --output <scratchpad>/<topic>.png <topic>.drawio.svg
```

## Composition

`--layout` is not used: it moves shapes out of their lanes and over each other. Every position is chosen.

### Measures

Positions and sizes are multiples of 10, except an event's, and a small shape is centered on its row.

| What | Measure |
| --- | --- |
| Task | 120 × 70 |
| Event | 36 × 36 |
| Gateway | 50 × 50 |
| Pool's and lane's name strip (`startSize`) | 30 |
| Lane | 150 high, with its row of shapes centered in it |
| C4 box | 220 × 120; a data store is 220 × 130 |
| State | 130 × 60 |
| Class and table | 200 to 240 wide, a 32 header, 20 per row |
| Chen entity, relationship, and attribute | 120 × 50, 100 × 60, and 90 × 40 |
| Lifeline's head | 160 × 44, one every 260 |
| Gap between shapes | 60; with a label on the line, the label's width plus 60 |
| Gap between rows in C4 | 120 |
| Shape to the border of what holds it | 30, below the holder's title |

A shape grows when its text does not fit, and the others of its kind grow with it.

### Text

| Level | Style |
| --- | --- |
| Title, where the notation asks for one | `fontSize=18;fontStyle=1;` |
| Name of an element that has details below it, or of a pool | `fontSize=14;fontStyle=1;` |
| Name of a lane, a boundary, or a row | `fontSize=12;fontStyle=1;` |
| Everything else | `fontSize=12;` |
| Subtitle and secondary detail, on white | `fontSize=12;fontColor=#4B5563;` |

- **An element with a name and details is one cell with `html=1`**, and its `value` is escaped HTML with a
  size per level: `&lt;b style=&quot;font-size:14px&quot;&gt;Orders API&lt;/b&gt;&lt;br&gt;[Container: Go]`.
  With `html=0` a cell has one text style.
- A text cell is `text;strokeColor=none;fillColor=none;`.
- **The name of an event, a gateway, or any small shape is its own text cell**, 120 wide, next to it. As the
  shape's own label it wraps at the shape's width and the rest is cut.
- That cell goes on a side with no line: below by default, above when an arrow comes from below, and to the
  upper right of a gateway whose top and right are both used.

### Lines

- **Every line sets its exit and entry** (`exitX`, `exitY`, `entryX`, `entryY`), in the middle of a side
  unless several share it. `edgeStyle=orthogonalEdgeStyle` is required for points of its own
  (`<Array as="points">`) to count.
- **A straight line joins two points with the same x or the same y.** A difference of 1 already draws a step.
  Between shapes of different sizes, compute the fraction: `(x − left) / width`.
- The main path is one straight row. A branch leaves from the top or the bottom, and a return runs through a
  free row, never across shapes.
- Several lines into the same shape join in one trunk, with the same points, and each keeps its label on its
  own stretch.
- **A label sits on a straight stretch**, never on a corner, with `labelBackgroundColor=#ffffff`. The `x` of
  the line's `mxGeometry` moves it: `-1` is the source, `0` the middle, `1` the target. A gateway's answers
  stay close to it, at about `-0.6`.
- A label over a border moves along its line until it is clear.

### Weight

The border of what holds the others, such as a pool or a boundary, has `strokeWidth=1.5`, and everything else
the default, unless the notation fixes it. Gray fills only a header or a closed pool: `#E5E7EB` or `#F3F4F6`.

### Legend

C4 always has one. Another notation has one only when it draws something its standard does not define,
such as a dashed table that is not built yet, and the legend holds only that.

One row at the bottom, aligned with the left border: the word `Legend`, then a 36 × 20 sample of each shape,
color, and line the diagram uses, with its meaning. Acronyms go in the line below.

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
| Expanded subprocess | the task, with `verticalAlign=top;align=left;spacingLeft=8;` and no `taskMarker`; what it holds are its children |
| Event subprocess | the expanded subprocess, with `dashed=1;dashPattern=1 3;` |
| Transaction | the subprocess, with `bpmnShapeType=transaction;` |
| Call activity | the collapsed subprocess, or a task with its marker, with `bpmnShapeType=call;` |
| Markers at the bottom | `isLoopStandard=1;` (loop), `isLoopMultiParallel=1;`, `isLoopMultiSeq=1;`, `isLoopComp=1;` (compensation), `isAdHoc=1;` |
| Event | `shape=mxgraph.bpmn.event;outline=<position>;symbol=<type>;` |
| Exclusive, parallel, or complex gateway | `shape=mxgraph.bpmn.gateway2;gwType=<exclusive, parallel, or complex>;` |
| Inclusive gateway | `shape=mxgraph.bpmn.gateway2;gwType=none;outline=end;symbol=general;` |
| Event-based gateway | `shape=mxgraph.bpmn.shape;perimeter=rhombusPerimeter;background=gateway;outline=catching;symbol=multiple;` |
| Data object | `shape=mxgraph.bpmn.data2;size=12;`, 40 × 50; a collection adds `isCollection=1;`, an input or an output `bpmnTransferType=<input or output>;` |
| Data store | `shape=datastore;`, 50 × 50 |
| Group | `rounded=1;arcSize=6;dashed=1;dashPattern=8 3 1 3;fillColor=none;verticalAlign=top;` |
| Annotation | `shape=mxgraph.flowchart.annotation_1;align=left;spacingLeft=8;` |
| Sequence flow | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=block;endFill=1;` |
| Default flow | the sequence flow, with `startArrow=dash;startSize=8;` |
| Conditional flow, from an activity | the sequence flow, with `startArrow=diamondThin;startFill=0;startSize=14;` |
| Message flow | `edgeStyle=orthogonalEdgeStyle;rounded=0;dashed=1;dashPattern=6 4;startArrow=oval;startFill=0;endArrow=block;endFill=0;` |
| Association | `dashed=1;dashPattern=1 3;endArrow=none;`; with data, `endArrow=open;` in the direction it goes |

- `<marker>`: `user`, `service`, `send`, `receive`, `manual`, `businessRule`, `script`.
- `<position>`: `standard` (start), `eventInt` and `eventNonint` (start of an event subprocess), `catching`,
  `throwing`, `boundInt`, `boundNonint`, `end`.
- `<type>`: `general` (none), `message`, `timer`, `error`, `escalation`, `signal`, `conditional`, `link`,
  `cancel`, `compensation`, `multiple`, `parallelMultiple`, `terminate`.
- A boundary event is centered on the bottom border of its activity, in the straight part, and its name goes
  to the lower left, clear of the line that leaves it. The activity's text has `spacingBottom=16;` when it has
  two lines.
- A task's text has `spacing=6;spacingTop=10;`, so it stays clear of the icon.
- A closed pool is a row above or below the process, 60 away, and the message flows' labels sit in that gap.
- `gwType=inclusive` draws an empty diamond, and `subProcess=1` draws no `+`.
- A lane and what it holds are children of the pool. A message flow is a child of the root layer
  (`parent="1"`).

### C4

| Element | Style |
| --- | --- |
| Person | `rounded=1;absoluteArcSize=1;arcSize=40;fillColor=#08427B;strokeColor=#052E56;fontColor=#FFFFFF;` |
| Our system, container, or component | `rounded=1;absoluteArcSize=1;arcSize=12;fillColor=#1168BD;strokeColor=#0B4884;fontColor=#FFFFFF;` |
| Our data store | `shape=cylinder3;size=10;boundedLbl=1;fillColor=#1168BD;strokeColor=#0B4884;fontColor=#FFFFFF;` |
| Someone else's system | `rounded=1;absoluteArcSize=1;arcSize=12;fillColor=#6B7280;strokeColor=#4B5563;fontColor=#FFFFFF;` |
| Not built yet, ours | `rounded=1;absoluteArcSize=1;arcSize=12;dashed=1;strokeWidth=2;fillColor=#FFFFFF;strokeColor=#1168BD;fontColor=#1168BD;` |
| Boundary of a system or a container | `rounded=0;fillColor=none;strokeColor=#111827;strokeWidth=1.5;verticalAlign=top;align=left;spacingLeft=8;` |
| Deployment node | `rounded=0;fillColor=#FFFFFF;strokeColor=#6B7280;verticalAlign=top;align=left;spacingLeft=8;` |
| Relation | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=block;endFill=1;strokeColor=#334155;jumpStyle=arc;` |

A box's text is one cell with `html=1;spacing=8;`: the name in bold 14, `[Type: technology]` in the line below,
an empty line, and the description, all in white.

### UML

| Element | Style |
| --- | --- |
| Lifeline | `shape=umlLifeline;perimeter=lifelinePerimeter;size=40;container=0;` |
| Execution | `rounded=0;`, 12 wide, centered on the lifeline; a nested one moves 6 to the right |
| Destruction | `shape=umlDestroy;strokeWidth=2;`, 20 × 20, at the end of the lifeline |
| Fragment, and reference (`ref`) | `shape=umlFrame;width=44;height=22;fillColor=none;` |
| Line between operands | `dashed=1;endArrow=none;` |
| Synchronous message | `endArrow=block;endFill=1;` |
| Asynchronous message | `endArrow=open;endFill=0;` |
| Reply, and creation | `dashed=1;endArrow=open;endFill=0;` |
| State | `rounded=1;absoluteArcSize=1;arcSize=24;`; a composite one adds `verticalAlign=top;` and holds its states as children |
| Initial state | `ellipse;fillColor=#111827;` |
| Final state | `ellipse;shape=endState;fillColor=#111827;` |
| Choice | `rhombus;`, 30 × 30 |
| Fork and join | `rounded=0;fillColor=#111827;`, 6 thick |
| Junction | `ellipse;fillColor=#111827;`, 14 × 14 |
| History | `ellipse;`, 30 × 30, with `H` or `H*` inside |
| Entry point | `ellipse;`, 16 × 16, centered on the border |
| Exit point | `shape=sumEllipse;perimeter=ellipsePerimeter;`, 16 × 16, centered on the border |
| Terminate | `shape=umlDestroy;strokeWidth=2;`, 20 × 20 |
| Region line | `dashed=1;endArrow=none;` |
| Transition | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=open;endFill=0;` |
| Class | `swimlane;fontStyle=1;startSize=32;collapsible=0;swimlaneFillColor=#FFFFFF;` |
| Association | `endArrow=none;`, or `endArrow=open;endFill=0;` at an end it can be followed to |
| Generalization | `endArrow=block;endFill=0;endSize=12;` |
| Composition | `startArrow=diamondThin;startFill=1;startSize=14;endArrow=none;` |
| Aggregation | `startArrow=diamondThin;startFill=0;startSize=14;endArrow=none;` |
| Dependency | `dashed=1;endArrow=open;endFill=0;` |
| Realization | `dashed=1;endArrow=block;endFill=0;endSize=12;` |
| Note | `shape=note;size=14;align=left;spacingLeft=8;`, linked by `dashed=1;endArrow=none;` |

- A message has `verticalAlign=bottom;`, so its text sits above the line. It starts and ends at the border of
  the execution, not at the lifeline under it.
- A fragment covers every lifeline its messages touch, from 60 to the left of the first one, and starts 30
  below the message above it. A guard sits to the right of the execution it belongs to, never over it.
- An abstract class has `fontStyle=3;`. Each compartment of a class is a text cell, with a
  `line;strokeWidth=1;` cell between two of them.
- A multiplicity is a child of the line: `edgeLabel;resizable=0;` with `x="-1"` or `x="1"` in its geometry,
  aligned away from the line.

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
| Table | `swimlane;startSize=32;collapsible=0;fontStyle=1;fillColor=#E5E7EB;swimlaneFillColor=#FFFFFF;` |
| Columns | three text cells side by side, `text;align=left;verticalAlign=top;spacingLeft=8;`: the key in bold, the name, and the type in `fontColor=#4B5563;`, one line per column in each |
| Relation | `edgeStyle=orthogonalEdgeStyle;rounded=0;startFill=0;endFill=0;startSize=14;endSize=14;` |

`startArrow` and `endArrow` take the end: `ERmandOne` (exactly one), `ERzeroToOne`, `ERzeroToMany`,
`ERoneToMany`.

### User flow

| Element | Style |
| --- | --- |
| Screen | `shape=image;aspect=fixed;imageBorder=#111827;image=data:image/png,<base64>;` |
| Screen not designed yet | `rounded=0;dashed=1;` |
| Choice | `rhombus;` |
| Arrow | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=block;endFill=1;` |

The image goes inside the file, so it shows on every renderer. Its data has no `;base64`, which would end the
style there.

### Service blueprint

| Element | Style |
| --- | --- |
| Row | its name, a bold text cell 130 wide at the left; 110 high |
| Step | `rounded=0;`, 140 × 56; steps that happen together share a column |
| Line between rows | `dashed=1;strokeWidth=2;endArrow=none;` across the whole width, with its name in italics (`fontStyle=2;`) above its right end |
| Link | `edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=block;endFill=1;` |
