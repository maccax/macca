---
name: DoesEntityBoneHaveJoint
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# DoesEntityBoneHaveJoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the entity bone has a usable joint.

```lua
DoesEntityBoneHaveJoint(entity: Entity, boneIndex: integer): boolean
```

## Parameters

- `entity` (Entity): Entity in the world.
- `boneIndex` (integer): Jointed bone index from 1 to the bone count minus one.

## Returns

Checks whether the entity bone has a usable joint.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- boneIndex: jointed bone index from 1 to the bone count minus one
print(DoesEntityBoneHaveJoint(PlayerPedId(), boneIndex))
```
