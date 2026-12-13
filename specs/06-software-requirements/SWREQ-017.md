---
id: "SWREQ-017"
type: software_requirement
name: "Attention cue"
description: "Attention cue"
specification: "The software SHALL let a widget report through an optional Widget trait method, defaulting to 0, how many things need the user's attention, and SHALL draw that widget's border in red while the number is above zero, without producing any sound."
derives_from:
  - "SYSARCH-002"
  - "SYSARCH-006"
---

# Attention cue

The software SHALL let a widget report through an optional Widget trait method, defaulting to 0, how many things need the user's attention, and SHALL draw that widget's border in red while the number is above zero, without producing any sound.
