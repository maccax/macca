---
name: GetAttributeRank
kind: native
category: ATTRIBUTE
status: experimental
confidence: strong
---

# GetAttributeRank

Reads the current attribute rank, including its modifier. Missing attributes return zero.

```lua
GetAttributeRank(ped: Ped, attributeId: integer): integer
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `attributeId` (integer): Attribute index from 0 to 36. The ped must have a record for the selected attribute. Examples: 24, 33, 31, 30, 25, 27.

## Returns

Base rank plus its modifier, or zero for a missing record.

## Notes

Client only.

See also: SetAttributeBaseRank, SetSpecialAbilityMeter
