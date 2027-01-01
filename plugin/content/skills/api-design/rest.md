# REST

## Methods and status

- **The method keeps its promise**: `GET` changes nothing, and `PUT` and `DELETE` may be repeated with
  the same effect. `PUT` replaces the resource, and `PATCH` changes part of it.
- **The status is true.** An error never travels in a 200: caches, retries, and monitors read the status,
  not the body.
- **A job answers 202** with the `Location` where its state is read.
- **One status for invalid input across the API**, 400 or 422, the one the framework already returns.

## Errors

A new API follows [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457), Problem Details, sent as
`application/problem+json`:

```json
{
  "type": "https://api.example.com/problems/invalid-order",
  "title": "The order is not valid.",
  "status": 422,
  "detail": "Two fields need to change.",
  "request_id": "9f2c1e",
  "errors": [
    { "pointer": "#/quantity", "code": "too_small", "detail": "Must be at least 1." },
    { "pointer": "#/coupon", "code": "expired", "detail": "This coupon ended yesterday." }
  ]
}
```

- **`type` is the only identifier of the problem.** Callers compare it whole, so it never changes, and it
  is an absolute URL on a domain the project controls, ideally a page that explains the problem. A `code`
  beside it would be a second name for the same thing.
- **An error the status already explains has no `type`**, such as a plain 404. Its `title` is the status
  phrase.
- **`errors` lists every invalid field at once.** `pointer` is where the field is in the request. `code`
  is our addition to the RFC's example, so an interface translates the message without reading `detail`.
- **`request_id` is the correlation ID**, an extension member. Extensions follow the naming of the API's
  other fields.
- **An API with an error format of its own keeps it.** The RFC does not mean to replace one.

## Retries and concurrency

- **The idempotency key travels in the `Idempotency-Key` header**, the name in the [IETF
  draft](https://datatracker.ietf.org/doc/draft-ietf-httpapi-idempotency-key-header/), not yet a
  standard. The same key with another payload gets 422, and one whose first request is still running gets
  409.
- **The version is the `ETag`.** An update sends it in `If-Match`: a stale one gets 412, and a missing
  one gets [428](https://www.rfc-editor.org/rfc/rfc6585#section-3).
- **A 429, and a 503 the caller may retry, carry `Retry-After`.**

## Caching

**Each endpoint declares its cacheability** in `Cache-Control`, and anything user-specific is `private`
or `no-store`.

## Contract

**Every route is in an [OpenAPI](https://spec.openapis.org/oas/latest.html) 3.x document**, problem types
included.
