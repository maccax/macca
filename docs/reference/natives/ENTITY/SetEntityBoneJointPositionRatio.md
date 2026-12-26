---
name: SetEntityBoneJointPositionRatio
kind: native
category: ENTITY
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityBoneJointPositionRatio(PlayerPedId(), 0, 1.0)
```
