---
id: "SYSREQ-023"
type: "system_requirement"
name: "Safe file writes"
description: "Safe file writes"
specification: "The system SHALL write data files so that an interruption at any point leaves either the previous or the new contents complete, by writing a temporary file in the same folder, flushing it to disk and renaming it over the original."
derives_from:
  - "SCEN-006"
  - "SCEN-008"
---

# Safe file writes

The system SHALL write data files so that an interruption at any point leaves either the previous or the new contents complete, by writing a temporary file in the same folder, flushing it to disk and renaming it over the original.
