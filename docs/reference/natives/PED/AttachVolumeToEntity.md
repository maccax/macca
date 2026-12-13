---
name: AttachVolumeToEntity
kind: native
category: PED
status: experimental
confidence: probable
---

# AttachVolumeToEntity

Attaches a volume to an entity using a translation and rotation.

```lua
AttachVolumeToEntity(volumeId: integer, entity: Entity, offset: vector3, rotation: vector3, rotationOrder: integer, attachOption: boolean): void
```

## Parameters

- `volumeId` (integer): Handle of an existing spatial volume.
- `entity` (Entity): World entity used as the target or attachment reference.
- `offset` (vector3): Translation in the local frame, in world distance units.
- `rotation` (vector3): Three rotation components. Their unit and rotation order remain unconfirmed.
- `rotationOrder` (integer): Selector used when composing the three rotations. The mapping to axis orders remains unconfirmed. Observed values include 2.
- `attachOption` (boolean): Additional attach switch. The effect of each state is unresolved. Observed values include true.

## Returns

No return value.

## Notes

Experimental.
