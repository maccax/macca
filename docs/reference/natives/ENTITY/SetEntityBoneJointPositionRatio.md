---
name: SetEntityBoneJointPositionRatio
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityBoneJointPositionRatio

Requests a relative position for a movable joint and updates the entity.

```lua
SetEntityBoneJointPositionRatio(entity: Entity, boneIndex: integer, ratio: number): void
```

## Parameters

- `entity` (Entity): Entity in the world.
- `boneIndex` (integer): Jointed bone index from 1 to the bone count minus one.
- `ratio` (number): Requested relative position, zero observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- boneIndex: jointed bone index from 1 to the bone count minus one
SetEntityBoneJointPositionRatio(PlayerPedId(), boneIndex, 1.0)
```
