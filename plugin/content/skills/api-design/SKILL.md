+++
name = "api-design"
description = "Use when adding or changing an endpoint, a webhook, or an event, choosing the style of an API, calling a SOAP service, or reviewing an API contract: what callers rely on that the code alone does not show."
+++

# API Design

This skill decides the contract: what the API promises its callers. The stack is the repository's; when a
framework idiom conflicts with a rule here, name the conflict.

## Choose the style, then read its file

Planning counts: read the file before the plan that includes the style, not only before the code. Read only
the files of the styles the task touches; the rules below hold in all of them.

| Style | Signs that point to it | Read |
| --- | --- | --- |
| REST, the starting point | A public API, a browser, callers outside the team, records to create and change, or no clear sign | [`rest.md`](rest.md) |
| GraphQL | Clients that each need very different data; a search that crosses several tables, such as the catalog of a store | [`graphql.md`](graphql.md) |
| RPC | Heavy traffic between internal services, or streaming both ways: gRPC. Client and server in TypeScript, kept by one team: tRPC | [`rpc.md`](rpc.md) |
| SOAP | The other system requires it | [`soap.md`](soap.md) |
| Webhooks and events | Another system has to know that something happened, and nobody waits for an answer | [`events.md`](events.md) |

- **Weigh the signs case by case** and recommend a style with the reason. The user decides.
- **One project may mix styles**: a store may search in GraphQL and keep the rest in REST.
- **An API that exists keeps its style and its formats**, such as an error shape of its own. A format in the
  style's file is for a new API, or for one the user wants to move.

## Identifiers and values

- **Identifiers are opaque and stable.** A caller never parses one, and an exposed key is never sequential:
  it leaks volume and invites enumeration.
- **Money is never a float**: minor units, or a decimal with its currency code. Timestamps are UTC in one
  format.
- **Absent is one rule**: a field is either omitted or `null`, the same way across the API.

## Operations

- **Full replace and partial update are separate operations.** The partial one states which fields it
  touches and what an explicit `null` means.
- **Long-running work returns a job** with a terminal state and a failure reason, never a request held open.
- **A bulk operation declares its atomicity**: all or nothing, or a status per item.

## Collections

- **Every collection is bounded**, with a documented default and maximum page size.
- **Filters and sort keys are an allow-list.** A caller's expression never reaches the query engine.
- **The pagination style is the adopter's to choose**: ask it, with its cost. Keyset (cursor) holds on large
  or changing sets; offset re-scans what it skips and shifts rows when the data changes, and is simpler on
  small, stable ones.
- **The contract heads off N+1**: when the natural flow is "list, then fetch each one", it embeds the needed
  fields or offers a batch read.

## Errors

- **One error shape for the whole API, the one its style defines**, with one stable machine-readable
  identifier and the correlation ID. Callers branch on the identifier, never on the message.
- **An unexpected failure says nothing about the inside**: no query, path, or library message. The log keeps
  it, under the same correlation ID.
- **Retryability is explicit**: whether the caller may retry, and after how long.

## Reliability

- **An unsafe operation a caller may retry takes an idempotency key**, scoped to the caller, with a stated
  retention: the same key and payload return the first result; the same key with another payload is refused.
- **A mutable resource uses optimistic concurrency**: it returns a version, requires it on update, and
  rejects a stale one. Last-write-wins is a data-loss decision, never a default.
- **Which operations are rate limited, and on which key** (the caller's IP, an identity, or both) is the
  adopter's to choose: ask it. A limit that exists is documented, and the response tells the remaining quota
  and the reset time.

## Security

- **Input is parsed against a schema that rejects unknown fields**, and the fields the server owns
  (identity, role, tenant, status, totals, timestamps) are never accepted from the caller.
- **A record the caller may not read answers like a missing one**, in status, body, and timing.
- **An answer with a user's data is never kept in a shared cache.**

## Evolution

- **Breaking means any removal, rename, tightened validation, or changed status or error identifier**, even
  on a field "no one uses". Within a version, changes are additive only.
- **The contract is a file in the repository**, in the format the style's file names, with schemas, errors,
  auth rules, and compatibility policy. Its path follows the repository's stack.
- **Tests or CI check the contract against the implementation.** A contract that drifts is worse than none.

## Checklist

- [ ] The file of each style touched was read, and the style of a new API was recommended with its signs.
- [ ] Every operation has schemas, errors, and an authz rule in the contract, checked in tests or CI.
- [ ] Unknown fields rejected; server-owned fields unassignable; no existence leak.
- [ ] Collections bounded, filters allow-listed, pagination style asked.
- [ ] Retried writes idempotent; mutable resources use optimistic concurrency; rate-limit key asked.
