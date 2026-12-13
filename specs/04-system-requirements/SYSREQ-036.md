---
id: "SYSREQ-036"
type: "system_requirement"
name: "Reorder todos"
description: "Reorder todos"
specification: "The system SHALL move the selected unscheduled todo down one place among the unscheduled todos on J and up one place on K, keeping it selected, and SHALL leave scheduled and done todos where they are on J and K because their order follows their due dates."
derives_from:
  - "SCEN-013"
depends_on:
  - "SYSREQ-029"
---

# Reorder todos

The system SHALL move the selected unscheduled todo down one place among the unscheduled todos on J and up one place on K, keeping it selected, and SHALL leave scheduled and done todos where they are on J and K because their order follows their due dates.
