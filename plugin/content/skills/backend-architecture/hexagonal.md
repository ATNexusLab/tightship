# Hexagonal

The pattern is [Cockburn's ports and adapters](https://alistair.cockburn.us/hexagonal-architecture/). It
prescribes no folder, file name, or number of layers: those come from the language and the framework.

## What holds in any language

- **The domain depends on no framework, database, or transport.** Its files import the language, its own
  types, and nothing that would stop them from running alone.
- **What is outside sits behind a port**, an interface the inside declares in its own words. The adapter
  that fulfils it lives outside and depends on the port, never the other way around.
- **A module uses another only through its public interface.** The operation calls it directly, with no
  port in between unless the port is needed for one of the reasons below.

## The parts

| Part | Does |
| --- | --- |
| **Domain** | The rules and the data they act on, valid from the moment they are created |
| **Operation** (use case) | One thing the application does: asks the ports for data, applies the domain, asks the ports to save |
| **Port** | One need of the inside, in the terms of the domain |
| **Adapter that drives** | An entry: HTTP, a queue, a command, a schedule. Calls one operation, and never the domain around it |
| **Adapter that is driven** | Fulfils a port with a technology, and converts between its records and the domain |

A part gets its own file or folder by the contract's "Where code goes". A small module may hold its domain
and its operations side by side.

## When a port exists

- **The rules need something from outside**: stored data, another system, a message to send.
- **A test needs to control it**, such as the time or a generated identifier, because a rule depends on its
  value.

With no such need there is no port. [AWS
warns](https://docs.aws.amazon.com/prescriptive-guidance/latest/cloud-design-patterns/hexagonal-architecture.html)
that each adapter is one more layer to maintain.

- **A port is named by its purpose, never by its technology**: `payments`, not the vendor; `clock`, not the
  library.
- **It speaks the domain's types.** A row, an ORM model, or a vendor's response never crosses it.
- **It is as small as its use.** A method no operation calls does not exist.

## Tests

The domain and the operations are tested with no database or network, with simple substitutes for the
ports. Each driven adapter has its own test against the real technology, because a substitute never proves
the query.

## Parts with no rules

A module of plain records inside a hexagonal project does not carry the hexagon: propose it as layered, in
the plan, and read [`layered.md`](layered.md).
