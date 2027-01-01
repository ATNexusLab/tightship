# Backend

- **Trace one request end to end with time per hop.** The distribution across hops is the finding; the
  total is only the symptom.
- **Serial I/O is the default bug.** Independent calls awaited one after another. Done concurrently the
  ceiling is the slowest one, not the sum — and most "slow endpoint" reports are exactly this.
- **Timeouts and retries amplify.** A retry storm turns a slow dependency into an outage. Every outbound
  call needs a timeout shorter than its caller's, bounded retries with backoff and jitter, and a way to
  stop calling entirely.
- **Work that doesn't have to happen inside the request shouldn't.** Mail, thumbnails, webhooks,
  analytics, search indexing — off the response path.
- **Payload size is latency.** Over-fetching, unbounded collections, and serializing objects to render
  three fields. The contract's shape is `{{skill:api-design}}`'s call; measuring its cost is this one's.
- **Memory pressure looks like CPU.** Collection pauses appear as latency spikes with no hot path in the
  profile. Check allocation rate before optimizing an algorithm that isn't the problem.
