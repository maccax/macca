---
name: SetGroupSeparationRange
kind: native
category: PED
status: experimental
confidence: strong
---

# SetGroupSeparationRange

Sets the separation distance used by a ped group.

```lua
SetGroupSeparationRange(group: Group, separationRange: number): void
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.
- `separationRange` (number): Group separation distance, in world distance units.

## Returns

No return value.

## Notes

Client only.
