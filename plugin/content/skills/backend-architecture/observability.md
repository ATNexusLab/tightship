# Observability

Finding out, with the system running, what happened and where.

## Where to start

**Recommend a structured log with an identifier per request, from the first route.** It needs no new
service. Weigh these signs for metrics, numbers over time, and traces, the path of a request with the time
of each step:

- a request crosses more than one service, or a queue;
- there is a target of availability or response time to meet;
- the log does not explain a problem in production;
- the project already has somewhere to send them.

[OpenTelemetry](https://opentelemetry.io/docs/what-is-opentelemetry/) produces both and ties the project to
no vendor. Where they are stored is the repository's choice.

## The log

- **One JSON object per line, to standard output.** The application does not write or rotate files;
  [whoever hosts it](https://12factor.net/logs) decides where the log goes.
- **Every entry has** the time in UTC, the level, a fixed message, the request's identifier, and the
  service. What varies goes in fields of its own, never inside the message, so entries can be grouped and
  filtered.
- **Field names are the same everywhere**, and an identifier of the business (`orderId`) keeps its name.

| Record | With |
| --- | --- |
| Each request, once, at the end | Route pattern, status, duration, and who called |
| Each failure, once, where it is handled | The error with its stack, and the operation |
| Each call to an outside service | Which one, result, and duration |
| Each decision somebody will ask about later | What was decided, and on which record |
| Each message or job | Its identifier, the attempt, and the result |

- **A failure recorded and passed on is recorded twice.** The place that handles it writes it.
- **The level says who acts**: error, somebody has to look; warning, it was absorbed and may get worse;
  info, the normal course. A refusal the caller caused is not an error.
- **Health checks stay out**, or are counted and not listed.
- **Who changed what, kept as proof, is data and not log**: it goes in the database, because logs expire.

What must never be recorded is in the "Output & errors" case of `{{skill:security-audit}}`.

## Following a request

- **The identifier is the trace ID of [W3C Trace Context](https://www.w3.org/TR/trace-context/)**, in the
  `traceparent` header, from the first log. When traces arrive, nothing changes name.
- **A valid one that arrives is kept; otherwise the entry creates one.** A malformed value is ignored. It
  identifies a request and never authorizes anything.
- **It goes along** with each call to another service and inside each message, so the consumer's log joins
  the request's. A scheduled job creates its own.
- **It travels in the context the language offers**, not as a parameter of every function, and it is the
  correlation ID an error response carries.

## Metrics and traces

- **Start with three numbers per route and per job**: how many, how many failed, and how long, by
  percentile.
- **A label has few possible values.** A user or an order in a label multiplies the series until storing
  them fails; that detail belongs to the log and the trace.
- **An alert asks for an action.** It fires on what the user feels, such as failures or delay, and one
  nobody acts on is removed.
- **Traces may be sampled, and failures are kept.**

How to read the numbers and find the slow step is `{{skill:performance-analysis}}`.
