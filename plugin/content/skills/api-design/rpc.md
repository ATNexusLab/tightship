# RPC

Read the common rules, then only the section of the project's technology.

## Common to every RPC

- **An operation is a verb and what it acts on**, such as `CancelOrder`. One that takes a field saying
  what to do is several operations in one.
- **Each operation declares whether it can be repeated.** The client library may retry by itself, so one
  that cannot be repeated takes the idempotency key in the request.
- **Errors use the technology's own codes**, the closest one, never a success with an error inside.
- **Every call has a time limit**, and the server stops the work when it passes.
- **A remote call is not a local one**: an operation called in a loop becomes one that takes the list.

Any technology missing below follows these rules and its official docs, found and read first. The plan
names the page used.

## gRPC

- **The `.proto` file is the contract**, in a package with its version, such as `orders.v1`. CI runs a
  check for breaking changes against the previous one, such as
  [`buf breaking`](https://buf.build/docs/breaking/).
- **A field number is never reused, and a type never changes.** A field is deprecated first. Once no
  caller uses it, its number and its name are
  [`reserved`](https://protobuf.dev/best-practices/dos-donts/).
- **The first value of an enum is `_UNSPECIFIED`**, because an old client reads a new value as unset.
- **The client sets a deadline on every call.** There is none by default, and it [may wait
  forever](https://grpc.io/docs/guides/deadlines/). A service that calls another passes the deadline on.
- **The [status](https://grpc.io/docs/guides/status-codes/) says whether to retry**: `UNAVAILABLE`, the
  same call again; `ABORTED`, read again and redo, as with a stale version; `FAILED_PRECONDITION`, not
  until the state changes.
- **The identifier of an error is the `reason` of an [`ErrorInfo`](https://google.aip.dev/193)** in the
  details, and invalid fields go in a `BadRequest`. Check first that the libraries on both sides support
  details.

## Connect

- **The contract, the codes, and the rules on fields are gRPC's**, above: it reads the same `.proto`.
- **It answers three [protocols](https://connectrpc.com/docs/introduction)**: its own, gRPC, and
  gRPC-Web. A browser calls it with no proxy in between.
- **A method marked `NO_SIDE_EFFECTS` [can be called with
  `GET`](https://connectrpc.com/docs/go/get-requests-and-caching)** and cached. Mark only one that
  changes nothing.

## tRPC

- **The types of the router are the contract**, and the compiler checks it, so client and server live in
  one repository and are deployed together, or the server accepts the previous client for a while.
- **Every input has a schema.** The types vanish when the code runs, and whoever calls the address by
  hand ignores them.
- **The message of an unexpected error is replaced** in the `errorFormatter`. By default the client [gets
  the original one](https://trpc.io/docs/server/error-handling), with whatever table or path it names.
- **A caller outside the team gets REST** for the operations it needs, with the rules of
  [`rest.md`](rest.md).

## oRPC

- **The rules of tRPC on inputs and deployment hold.**
- **An error the caller can expect is [declared in the
  procedure](https://orpc.dev/docs/error-handling)**, and the client gets its type. Its `message` and
  `data` reach the client, so neither carries anything internal.
- **A caller outside the team uses the OpenAPI side of the same router.** The [document it
  generates](https://orpc.dev/docs/openapi/openapi-specification) is the contract, checked in CI.

## JSON-RPC

- **The contract is an [OpenRPC](https://spec.open-rpc.org/) document**, since the
  [format](https://www.jsonrpc.org/specification) defines none.
- **The codes from -32768 to -32000 are reserved.** The project's own are integers outside that range,
  listed in the contract, with details in `data`.
- **A request with no `id` gets no answer, not even an error.** It serves only what may be lost.
- **A batch has a maximum size**, and its answers may come in any order: the client matches them by `id`.
