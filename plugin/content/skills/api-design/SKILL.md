+++
name = "api-design"
description = "Use when adding or changing an endpoint, a webhook, or an event, or reviewing an API contract: what callers rely on that the code alone does not show."
+++

# API Design

This skill decides the contract: what the API promises its callers. The stack is the repository's; when a
framework idiom conflicts with a rule here, name the conflict.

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

## Errors

- **One error shape for the whole API**, with a stable machine-readable `code` and the correlation ID.
  Callers branch on the code, never on the message.
- **Retryability is explicit**: whether the caller may retry, and after how long (`Retry-After`).

## Reliability

- **An unsafe operation a caller may retry takes an idempotency key**, scoped to the caller, with a stated
  retention: the same key and payload return the first result; the same key with another payload is a
  conflict.
- **A mutable resource uses optimistic concurrency**: it returns a version or entity tag, requires it on
  update, and rejects a stale one with 412. Last-write-wins is a data-loss decision, never a default.
- **Which routes are rate limited, and on which key** (the caller's IP, an identity, or both) is the
  adopter's to choose: ask it. A limit that exists is documented, with headers for the remaining quota and
  the reset time.

## Security

- **Input is parsed against a schema that rejects unknown fields**, and the fields the server owns
  (identity, role, tenant, status, totals, timestamps) are never accepted from the caller.
- **A record the caller may not read answers like a missing one**, in status, body, and timing.

## Caching and payload

- **Each endpoint declares its cacheability**, and anything user-specific is `private`.
- **The contract heads off N+1**: when the natural flow is "list, then fetch each one", it embeds the needed
  fields or offers a batch read.

## Evolution and the contract artifact

- **Breaking means any removal, rename, tightened validation, or changed status code**, even on a field
  "no one uses". Within a version, changes are additive only.
- **Every HTTP route lives in an [OpenAPI](https://spec.openapis.org/oas/latest.html) 3.x document, and
  every message or event channel in an [AsyncAPI](https://www.asyncapi.com/docs/reference/specification)
  3.x document**, with schemas, errors, auth rules, and compatibility policy. The file path follows the
  repository's stack.
- **Tests or CI check the document against the implementation.** A document that drifts is worse than none.

## Other styles

- **GraphQL**: depth and complexity limits, authorization per field, and introspection off in production.
- **RPC with an IDL**: field numbers are never reused; a field is deprecated, never deleted.
- **Outbound webhooks**: signed with a timestamp against replay, delivered at least once, so the receiver
  dedupes by event ID.
- **Events**: a stable key, stated ordering guarantees, and a path for poison messages.

## Checklist

- [ ] Every operation has schemas, errors, and an authz rule, in OpenAPI or AsyncAPI, checked in tests or CI.
- [ ] Unknown fields rejected; server-owned fields unassignable; no existence leak.
- [ ] Collections bounded, filters allow-listed, pagination style asked.
- [ ] Retried writes idempotent; mutable resources use optimistic concurrency.
- [ ] Rate-limit key asked; cacheability declared.
