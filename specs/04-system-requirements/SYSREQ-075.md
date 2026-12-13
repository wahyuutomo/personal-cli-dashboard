---
id: "SYSREQ-075"
type: "system_requirement"
name: "Repeating todos"
description: "Repeating todos"
specification: "The system SHALL treat a todo with a due date and an every:day, every:weekday, every:week, every:month or every:year token as repeating, and SHALL move its due date or time to the next repeat after now instead of marking it done when it is completed."
derives_from:
  - "SCEN-031"
depends_on:
  - "SYSREQ-034"
---

# Repeating todos

The system SHALL treat a todo with a due date and an every:day, every:weekday, every:week, every:month or every:year token as repeating, and SHALL move its due date or time to the next repeat after now instead of marking it done when it is completed.
