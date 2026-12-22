---
name: TryGetEntityBoneTransform
kind: native
category: ENTITY
status: stable
confidence: verified
---

# TryGetEntityBoneTransform

Looks up a spatial entry on the entity by key. On success it writes two 16-byte outputs containing position and a rotation derived from the bone transform.

```lua
TryGetEntityBoneTransform(entity: Entity, boneKey: integer, mode: boolean): (boolean, vector3, vector3)
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `boneKey` (integer): 32-bit key for the spatial entry to look up.
- `mode` (boolean): Processing mode. The full mapping is unconfirmed.

## Returns

- `result` (boolean): result
- `positionOut` (vector3): positionOut
- `rotationOut` (vector3): rotationOut

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
local result, positionOut, rotationOut = TryGetEntityBoneTransform(PlayerPedId(), 0, true)
print(result, positionOut, rotationOut)
```

See also: GetEntitySpeed
