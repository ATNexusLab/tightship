# Maintainability — `MNT`

How the product is edited.

<a id="nfr-mnt-01"></a>

## NFR-MNT-01 — One canonical copy per piece

The system shall have exactly one canonical copy of each workflow piece and generate every harness's version
from it. A harness holds only its differences from that copy, each with its reason.

| Attribute | Value |
| --- | --- |
| Rationale | A piece edited in several copies diverges ([BR-02](../business-rules.md#br-02)). |
| Source | Maintainer, elicitation 2026-10-14; overrides by [#222](https://github.com/ATNexusLab/tightship/issues/222) |
| Priority | Must |
| Status | approved |
| Milestone | M1 |
| Since | v1.0.0 |

**Acceptance criteria**

- **NFR-MNT-01.1** — Changing one piece's text means editing 1 file, and every harness's plugin built
  afterward carries the change, except where a harness overrides that text.
- **NFR-MNT-01.2** — Changing a text that a harness overrides fails the build until that override is reviewed.
- **NFR-MNT-01.3** — 100% of the changes a harness makes to a canonical piece state their reason.
