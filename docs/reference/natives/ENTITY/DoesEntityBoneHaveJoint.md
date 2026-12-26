---
name: DoesEntityBoneHaveJoint
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DoesEntityBoneHaveJoint

Checks whether the entity bone has a usable joint.

```lua
DoesEntityBoneHaveJoint(entity: Entity, boneIndex: integer): boolean
```

## Parameters

- `entity` (Entity): Entity in the world.
- `boneIndex` (integer): Jointed bone index from 1 to the bone count minus one.

## Returns

True if the entity's bone has a usable joint.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityBoneHaveJoint(PlayerPedId(), 0))
```
