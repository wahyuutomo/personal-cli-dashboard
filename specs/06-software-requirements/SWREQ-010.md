---
id: "SWREQ-010"
type: software_requirement
name: "Safe writes and file stamps"
description: "Safe writes and file stamps"
specification: "The software SHALL provide one safe-write function (temp file in the same folder, sync, keep permissions, atomic rename, following symlinks) and one stamp function (modification time and size, or none if the file is missing) used by every widget that writes or watches files."
derives_from:
  - "SYSARCH-009"
depends_on:
  - "SWREQ-005"
---

# Safe writes and file stamps

The software SHALL provide one safe-write function (temp file in the same folder, sync, keep permissions, atomic rename, following symlinks) and one stamp function (modification time and size, or none if the file is missing) used by every widget that writes or watches files.
