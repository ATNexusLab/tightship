# Messaging and Scheduled Jobs

Work that leaves the request: an e-mail after an order, a file to process, a nightly closing.

## Where to start

**Recommend a queue in the database the project already has.** It adds no service to run, and the message
is saved in the same transaction as the data. Weigh these signs for a message broker, a service that only
carries messages:

- other systems consume the same messages;
- the volume already weighs on the database;
- old messages have to be read again;
- the project already runs one.

Prefer the queue the framework brings, or an established library, to one written by hand. Both kinds may
live in the same project.

## Nothing is lost

- **The data and the message are saved together.** With the queue in the same database, both go in one
  transaction. With a broker, the message is first saved in an outbox, a table of messages to send, in the
  same transaction as the data, and a separate process publishes it. Saving and then publishing loses the
  message when the process stops between the two.
- **A message is confirmed only after its work is done**, never on arrival.
- **A process that is stopping finishes the message in hand**, or gives it back to the queue.

## Nothing is done twice

Every queue may deliver a message again, and [the outbox may publish one
again](https://microservices.io/patterns/data/transactional-outbox.html). The consumer is what makes the
repetition harmless:

- **Each message has an identifier**, and the consumer records it in the same transaction as the effect.
  One already recorded is confirmed and skipped.
- **An effect outside the database**, such as a charge, passes the identifier to the other system as its
  idempotency key. When that system takes none, the user hears that a repetition is possible, and which one
  is worse: doing it twice or not at all.
- **Order is not assumed.** Where it matters, the message carries a version or the consumer reads the
  current state.

## What keeps failing

- **Attempts are limited and spaced out.** A failure that will never pass, such as an invalid message, is
  not tried again.
- **After the last attempt the message goes to the dead letters**, a place of its own, with the error and
  the identifier, so it does not block the ones behind it.
- **A dead letter raises an alert**, and there is a way to send it again after the fix.

## The message

It carries identifiers and what the consumer cannot look up, not the whole record. Its format is a contract
once another system reads it: the events part of `{{skill:api-design}}`, loaded with
{{capability:skill-tool}}.

## Scheduled jobs

- **One run at a time**, even with several copies of the application up: a lock, or a scheduler that
  guarantees it.
- **A run may repeat or be missed.** The job works from what is pending in the data, not from the hour it
  was called, so the next run covers the one that failed.
- **The time zone is written down** when the hour matters to a person.
- **A job that did not run is noticed**: the last success is recorded and its absence raises an alert.
- **A long job works in batches** and continues from where it stopped.
- **The schedule is an entry**: it calls the same operation a route would, and holds no rule.
