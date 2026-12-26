---
name: TryGetEntityBoneTransform
kind: native
category: ENTITY
status: stable
confidence: verified
---

# TryGetEntityBoneTransform

Reads where a bone of the entity is, and how it is turned.

```lua
TryGetEntityBoneTransform(entity: Entity, boneKey: integer, mode: boolean): (boolean, vector3, vector3)
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `boneKey` (integer): 32-bit key for the spatial entry to look up.
- `mode` (boolean): Processing mode. The full mapping is not confirmed yet.

## Returns

- `found` (boolean): True when the game found it.
- `position` (vector3): Where the bone is.
- `rotation` (vector3): Its rotation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
local found, position, rotation = TryGetEntityBoneTransform(PlayerPedId(), 0, true)
print(found, position, rotation)
```

See also: GetEntitySpeed
