# The standard of each doc type

Each doc type follows one standard, chosen in this order: a global standard the industry already uses,
then ISO, then the convention of the doc's ecosystem, and our own convention only where none of those
exists. A doc type missing from the table is chosen by the same order.

| Doc type | Standard | Rung |
| --- | --- | --- |
| SRS | ISO/IEC/IEEE 29148 and the ISO/IEC 25010 quality model, with [SemVer](https://semver.org/) on the document | ISO |
| SRS changelog | Keep a Changelog, as `{{skill:requirements-engineering}}` sets it | ecosystem |
| Business processes | ours, [`processes.md`](processes.md); its diagram in BPMN (`{{skill:diagrams}}`) | own |
| Architecture | [arc42](https://arc42.org/overview) sections | global |
| API contracts | [OpenAPI](https://spec.openapis.org/oas/latest.html) for REST, oRPC, and webhooks, [AsyncAPI](https://www.asyncapi.com/docs/reference/specification/latest) for events, and the format of the style itself for the rest: the GraphQL schema, `.proto`, WSDL, [OpenRPC](https://spec.open-rpc.org/), or the types of a tRPC router (`{{skill:api-design}}`) | global |
| Diagrams | the notation `{{skill:diagrams}}` picks for the question | by notation |
| Design tokens | the names and types of the [Design Tokens Format 2025.10](https://www.designtokens.org/TR/2025.10/) (W3C DTCG), in a Markdown table | global |
| Brand, screens | ours; a screen cites [ISO 9241-161](https://www.iso.org/standard/85790.html) for its components | own |
| Sprints | the [Scrum Guide 2020](https://scrumguides.org/scrum-guide.html): Sprint Goal, Product Goal, Definition of Done | global |
| Roadmap | ours: milestones, then epics | own |
| Feature spec | ours, `{{skill:spec-writing}}`; its scenarios in [Gherkin](https://cucumber.io/docs/gherkin/reference/) | own |
| ADR | [Nygard's format](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions), plus `Alternatives considered` | global |
| User-facing pages, in `guides/` | [Diátaxis](https://diataxis.fr/): each page is a tutorial, a how-to guide, a reference, or an explanation; a page that mixes two is split, and the folder's index names each page's type | global |
| Presentation docs | [ISO 24495-1](https://www.iso.org/standard/78907.html) (plain language) for every page, and [Diátaxis](https://diataxis.fr/) for the manual, in [`presentation.md`](presentation.md) | ISO / global |
| README, runbook | ours, `{{skill:technical-writing}}` | own |
