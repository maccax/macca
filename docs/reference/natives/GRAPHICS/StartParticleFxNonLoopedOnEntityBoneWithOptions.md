---
name: StartParticleFxNonLoopedOnEntityBoneWithOptions
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# StartParticleFxNonLoopedOnEntityBoneWithOptions

Requests a one-shot particle effect on an entity bone. The return value is always zero, even if the effect starts.

```lua
StartParticleFxNonLoopedOnEntityBoneWithOptions(effectKey: Hash, entity: Entity, boneIndex: integer, offset: vector3, rotation: vector3, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, mode: integer = 0): int64
```

## Parameters

- `effectKey` (Hash): Loaded effect hash.
- `entity` (Entity): Valid world entity.
- `boneIndex` (integer): Valid bone index for this skeleton.
- `offset` (vector3): Local offset from the bone.
- `rotation` (vector3): Local rotation, unit unconfirmed.
- `scale` (number): Positive effect scale.
- `axisX` (boolean): Effect option for the X axis.
- `axisY` (boolean): Effect option for the Y axis.
- `axisZ` (boolean): Effect option for the Z axis.
- `mode` (integer): Extra mode, values unconfirmed.

## Returns

Requests a one-shot particle effect on an entity bone. The return value is always zero, even if the effect starts.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
StartParticleFxNonLoopedOnEntityBoneWithOptions(effectKey, entity, boneIndex, offset, rotation, scale, axisX, axisY, axisZ)
```
