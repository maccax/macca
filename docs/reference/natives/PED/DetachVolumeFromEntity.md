---
name: DetachVolumeFromEntity
kind: native
category: PED
status: experimental
confidence: strong
---

# DetachVolumeFromEntity

Detaches a volume from an entity.

```lua
DetachVolumeFromEntity(volumeId: integer, entity: Entity): void
```

## Parameters

- `volumeId` (integer): Handle of an existing spatial volume.
- `entity` (Entity): World entity used as the target or attachment reference.

## Returns

No return value.

## Notes

Client only.
