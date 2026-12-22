# Service blueprint

**Source:** Bitner, Ostrom, and Morgan,
[Service Blueprinting: A Practical Technique for Service Innovation](https://cmr.berkeley.edu/2008/05/50-3-service-blueprinting-a-practical-technique-for-service-innovation/)
(California Management Review 50(3), 2008, pages 66 to 94). It is an article, not a formal standard.

## Standard

Five rows, from top to bottom, and three lines between them:

| Row | Holds |
| --- | --- |
| Physical evidence | What the customer comes in contact with at each step: a counter, a form, a page, a message |
| Customer actions | Every step the customer takes, in order from left to right |
| *Line of interaction* | Each link that crosses it is a moment of truth |
| Onstage contact employee actions | What an employee does in front of the customer |
| *Line of visibility* | The customer sees what is above it and nothing below it |
| Backstage contact employee actions | What those employees do out of sight, a phone call to the customer included |
| *Line of internal interaction* | Separates contact employees from the rest of the organization |
| Support processes | What people and units with no customer contact do so that the service happens |

- The blueprint covers one service for one kind of customer.
- It is built in this order: customer actions, onstage and backstage actions, support processes, the links
  between them, and the physical evidence last.
- Vertical links show which support each step depends on.
- A self-service step, such as a site or a kiosk, has an onstage technology row in place of the employee's
  row, or next to it when both serve the customer.

## Convention

- The five rows are always there. One with nothing in it says why.
- Time, failure points, and costs, which the article allows, are added only when a requirement asks for them.
- A support process with several people and hand-offs is a box here and a BPMN diagram of its own.
- Each customer action is a column. What happens because of it sits in the same column, so the links between
  rows are vertical.
- Boxes hold a verb and an object and name no technology.
