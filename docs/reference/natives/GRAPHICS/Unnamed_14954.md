---
name: Unnamed_14954
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# Unnamed_14954

Starts a particle effect anchored to an entity bone. The returned handle can be used to adjust the running effect.

```lua
Unnamed_14954(effectKey: Hash, entity: Entity, boneIndex: integer, offset: vector3, rotation: vector3, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option: integer): integer
```

## Parameters

- `effectKey` (Hash): Key identifying the particle effect definition.
- `entity` (Entity): Entity whose component or state is accessed.
- `boneIndex` (integer): Attachment bone index on the entity.
- `offset` (vector3): Displacement in the attachment frame.
- `rotation` (vector3): Rotation components. Angular convention unresolved.
- `scale` (number): Scale factor.
- `axisX` (boolean): First axis option. Its precise transform is unresolved.
- `axisY` (boolean): Second axis option. Its precise transform is unresolved.
- `axisZ` (boolean): Third axis option. Its precise transform is unresolved.
- `option` (integer): 32-bit integer. The valid domain is unresolved.

## Returns

A value of type integer.

See also: UseParticleFxAsset, SetParticleFxLoopedEvolution

Nobody knows its real name yet: `Unnamed_14954` is a placeholder. An idea? Open an issue.
