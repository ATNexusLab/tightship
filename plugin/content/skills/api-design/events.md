# Webhooks and Events

A webhook calls another system over HTTP when something happens. An event is a message published for
whoever reads the queue or the broker. In both, the message may arrive twice, late, or out of order, and
nobody answers it.

This file is about what the message promises. How it is sent without being lost, with queues, the outbox,
and retries, is the messaging part of `{{skill:backend-architecture}}`, loaded with
{{capability:skill-tool}}.

## The message

- **It says what happened, in the past**: `order.paid`, not `update_order`. One type always has the same
  schema.
- **It has an identifier that stays the same in every retry**, the type, and when it happened. The
  receiver uses the identifier to skip what it already did.
- **Order is promised or denied in writing.** Where it matters, the message carries the version of the
  record, and the receiver ignores an older one.
- **It carries identifiers and what most receivers need**, not the whole record. A receiver without
  permission to read a field never gets it in a message.
- **A change adds fields.** Anything else is a new type, sent beside the old one until nobody reads it.

## Webhooks

A new one follows [Standard
Webhooks](https://github.com/standard-webhooks/standard-webhooks/blob/main/spec/standard-webhooks.md).

- **It is signed.** The headers are `webhook-id`, `webhook-timestamp`, and `webhook-signature`, and the
  signature covers the identifier, the time, and the body. A shared secret is never the same for two
  receivers. While a key is being changed, the message carries both signatures.
- **The receiver checks the signature over the raw body**, before parsing it, with a constant-time
  comparison, and refuses an old timestamp.
- **The receiver stores the message, answers 2xx, and works later.** Any other status, or a timeout, is a
  failure, and the sender tries again over days, further apart each time.
- **The sender turns off an address that answers 410 or fails for long**, and tells its owner by another
  channel.
- **The address comes from outside**, so the sender accepts only HTTPS, refuses internal addresses after
  resolving the name, and follows no redirect.
- **The contract is the `webhooks` field of the OpenAPI document**, from version 3.1 on.

## Events

- **An event other systems read takes the [CloudEvents](https://cloudevents.io/) attributes**: `id`,
  `source`, `type`, `specversion`, and usually `time`. `source` and `id` together identify it. One that
  stays inside the application does not need them.
- **The key that keeps messages in order is stable and documented**, such as the order's identifier.
  Order holds only among messages with the same key.
- **A message that always fails has a place to go**, so it does not block the ones behind it.
- **Every channel is in an [AsyncAPI](https://www.asyncapi.com/docs/reference/specification/latest) 3.x
  document**, with its key, its ordering, and how long messages are kept.
