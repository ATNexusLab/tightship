# Authentication

Who the person is and how the system remembers it. What an attacker tries is in `{{skill:security-audit}}`,
loaded with {{capability:skill-tool}} before this work is called done.

## Who checks the identity

**Recommend the accounts the framework brings**, or an established library when it brings none. Weigh these
signs for an external provider:

- the users already have an account in one, such as a company's employees;
- several systems share the login;
- the client or a regulation requires a central login;
- the team cannot maintain account recovery and a second factor.

Say the cost of each side. With its own accounts, the project answers for passwords, recovery, the second
factor, and limits on attempts, and the framework may cover only part of it. With a provider, it depends on
a service it cannot do without, and moving away later is hard.

- **Password hashing and login protocols are never written by hand.**
- **The provider is reached through [OpenID Connect](https://openid.net/developers/how-connect-works/)**,
  or SAML when a company's provider only offers that.
- **The provider says who the person is; the system decides what they may do.** The local user is linked to
  the provider's stable identifier, never to the e-mail alone, which can change hands.
- **Both can live together**: own accounts for customers, and the company's provider for employees.

## How the system remembers

| Who calls | Recommend | Why |
| --- | --- | --- |
| A browser | A session: the server keeps it, and a cookie scripts cannot read carries its identifier | Logout and blocking take effect at once, and a script cannot copy the credential |
| A mobile app, or another system | A short access token, and a refresh token where a person is signed in | There is no browser cookie to rely on |

- **The session comes from the framework**, as [OWASP
  recommends](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html).
- **With more than one server, sessions live in shared storage**, the database or a cache, never in the
  memory of one process.
- **A browser app that uses an external provider** keeps the provider's tokens on its own backend and gives
  the browser only the session. The [IETF draft for browser
  apps](https://datatracker.ietf.org/doc/html/draft-ietf-oauth-browser-based-apps) strongly recommends it
  for business applications and personal data.

## Renewal

- **A session has two limits**: one of inactivity and one in total. Both are the user's to confirm, in the
  table of routine values.
- **An access token lasts minutes, and the refresh token is exchanged at each use**, or tied to the client,
  as [RFC 9700](https://www.rfc-editor.org/rfc/rfc9700) requires of apps that cannot keep a secret. A
  refresh token used twice ends the whole chain: one of the two holders stole it.
- **Two requests renewing at the same moment** are expected in an app: it renews once and the others wait.

## Logout

- **It ends on the server**: the session is deleted, or the refresh token revoked. Erasing it only on the
  client leaves a copy that works.
- **An access token already issued lasts until it expires.** Say so to the user; when that is too long,
  shorten it or check a revocation list, which brings back a query per request.
- **Changing the password, blocking the person, or removing their access ends their other sessions.**
- **With an external provider, decide what logout means**: leaving this system, or the provider too.
