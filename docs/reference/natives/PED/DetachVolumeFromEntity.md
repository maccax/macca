---
name: DetachVolumeFromEntity
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
DetachVolumeFromEntity(zone, PlayerPedId())
```
