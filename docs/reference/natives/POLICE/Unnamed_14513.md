---
name: Unnamed_14513
kind: native
category: POLICE
status: experimental
confidence: strong
---

# Unnamed_14513

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queries a ped in relation to an incident. Returns one for a missing ped or an invalid short incident identifier.

```lua
Unnamed_14513(ped: Ped, incidentId: uint32, selector: integer, firstOption: boolean, secondOption: boolean, thirdOption: boolean): uint32
```

## Parameters

- `ped` (Ped): Current ped handle.
- `incidentId` (uint32): Incident identifier. A low half of 65535 selects the default result.
- `selector` (integer): Selects a variant or field for this operation.
- `firstOption` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `secondOption` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `thirdOption` (boolean): Switch accepting false or true. What it does on its own is not known yet.

## Returns

Returns 1 if the ped is unavailable or the incident identifier ends in 65535. Other values come from the incident query.

## Notes

The client has no matching result marker for this type.

Nobody knows its real name yet: `Unnamed_14513` is a placeholder. An idea? Open an issue.
