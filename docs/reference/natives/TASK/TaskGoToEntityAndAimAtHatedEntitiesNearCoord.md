---
name: TaskGoToEntityAndAimAtHatedEntitiesNearCoord
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskGoToEntityAndAimAtHatedEntitiesNearCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Makes the character move toward an entity while aiming at hostiles near the specified point.

```lua
TaskGoToEntityAndAimAtHatedEntitiesNearCoord(ped: Ped, target: Entity, aimPosition: vector3, moveBlendRatio: number, radius: number, mode: integer, aimFlags: uint32, aimOption: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `target` (Entity): Live target entity.
- `aimPosition` (vector3): Center of the area to search for hostile targets.
- `moveBlendRatio` (number): Requested movement blend ratio.
- `radius` (number): Positive area radius.
- `mode` (integer): Task mode. Use a known valid value.
- `aimFlags` (uint32): Aiming flags. The mask 64 is tested.
- `aimOption` (integer): Integer aiming option. Exact effect unknown.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TaskGoToEntityAndAimAtHatedEntitiesNearCoord(ped, target, aimPosition, moveBlendRatio, radius, mode, aimFlags, aimOption)
```
