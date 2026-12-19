---
name: SetGroupSeparationRange
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGroupSeparationRange(group, 1.0)
```
