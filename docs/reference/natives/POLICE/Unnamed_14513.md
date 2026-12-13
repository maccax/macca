---
name: Unnamed_14513
kind: native
category: POLICE
status: experimental
confidence: probable
---

# Unnamed_14513

Queries an entity and an incident descriptor with several switches. An invalid selector takes the default result path.

```lua
Unnamed_14513(ped: Ped, incidentId: uint32, selector: integer, firstOption: boolean, secondOption: boolean, thirdOption: boolean): uint32
```

## Parameters

- `ped` (Ped): Current ped handle.
- `incidentId` (uint32): Incident identifier. A low half of 65535 selects the default result.
- `selector` (integer): Selects a variant or field for this operation.
- `firstOption` (boolean): Switch accepting false or true. Its individual effect is unresolved. Observed values: 0.
- `secondOption` (boolean): Switch accepting false or true. Its individual effect is unresolved. Observed values: 1.
- `thirdOption` (boolean): Switch accepting false or true. Its individual effect is unresolved.

## Returns

Returns 1 if the ped is unavailable or the incident identifier ends in 65535. Other values come from the incident query.

## Notes

The client has no matching result marker for this type.

Nobody knows its real name yet: `Unnamed_14513` is a placeholder. An idea? Open an issue.
