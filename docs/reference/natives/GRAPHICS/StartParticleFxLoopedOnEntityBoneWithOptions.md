---
name: StartParticleFxLoopedOnEntityBoneWithOptions
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# StartParticleFxLoopedOnEntityBoneWithOptions

Starts a particle effect anchored to an entity bone. The returned handle can be used to adjust the running effect.

```lua
StartParticleFxLoopedOnEntityBoneWithOptions(effectKey: Hash, entity: Entity, boneIndex: integer, offset: vector3, rotation: vector3, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option: integer = 0): integer
```

## Parameters

- `effectKey` (Hash): Key identifying the particle effect definition.
- `entity` (Entity): Entity whose component or state is accessed.
- `boneIndex` (integer): Attachment bone index on the entity.
- `offset` (vector3): Displacement in the attachment frame.
- `rotation` (vector3): Rotation components. Angular convention not known yet.
- `scale` (number): Scale factor.
- `axisX` (boolean): First axis option. Its precise transform is not known yet.
- `axisY` (boolean): Second axis option. Its precise transform is not known yet.
- `axisZ` (boolean): Third axis option. Its precise transform is not known yet.
- `option` (integer): 32-bit integer. Which values are valid is not known yet.

## Returns

A value of type integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A name the game does not have, or an effect that starts the other way (looped or not), is told once in the F8 console, with the line of the script.

## Example

```lua
-- 'asset' holds the effect; 'bone' comes from GetEntityBoneIndexByName
local function effectOnBone(entity, bone, asset, effect)
    UseParticleFxAsset(asset)
    return StartParticleFxLoopedOnEntityBoneWithOptions(effect, entity, bone, vector3(0.0, 0.0, 0.0), vector3(0.0, 0.0, 0.0), 1.0, false, false, false)
end
```

See also: UseParticleFxAsset, SetParticleFxLoopedEvolution
