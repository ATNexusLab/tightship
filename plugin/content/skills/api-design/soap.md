# SOAP

It serves a system that requires it. A new API with no such requirement starts from REST.

## In every case

- **The WSDL, with its XSD schemas, is the contract.** The version is the partner's; a new service with
  no requirement uses [SOAP 1.2](https://www.w3.org/TR/soap12-part1/).
- **An error is a Fault**, never a normal answer with an error field. The identifier is in its `Subcode`
  or in its `Detail`, and the `Reason` is for people.
- **The XML reader refuses DTDs and external entities.** With them on, a message can [read files from the
  server](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html).
- **Each message received is [validated against the
  XSD](https://cheatsheetseries.owasp.org/cheatsheets/Web_Service_Security_Cheat_Sheet.html)**, with a
  maximum size checked before it is read.
- **TLS protects the channel.** A signature or encryption inside the message is added when the partner's
  rules ask for it, by a library, never by hand.

## Calling a service

- **A copy of the WSDL is in the repository**, and the client is generated from it. A generated file is
  never edited; a new WSDL generates it again, and the diff shows what the partner changed.
- **The generated types stay in one place**, which turns them into the project's own. The rest of the
  system never sees the partner's names or XML.
- **Every call has a time limit.** After it, nobody knows whether the partner did the work: look the
  operation up before sending it again, or use the identifier the partner's rules define for that.
- **A Fault and a failure of the network are told apart.** The first is an answer, and repeating the same
  message brings the same one unless the partner says it is temporary.
- **Tests use recorded messages**, with personal data removed, including one Fault.

## Offering a service

- **The contract is written before the code.** One generated from classes [may change with the
  library](https://docs.spring.io/spring-ws/docs/2.3.x/reference/html/why-contract-first.html).
- **The binding is document-literal**, with one element per message. The [WS-I
  profile](http://ws-i.org/profiles/BasicProfile-2.0-2010-11-09.html) forbids encoded bindings, and tools
  read this one best.
- **A new optional element in a request is the safe change.** A partner that validates the answers
  refuses an element it does not know, so any other change gets a new namespace, and the old one stays
  while a partner uses it.
- **The service is an entry like any other**: it calls the same operation a REST route would.
