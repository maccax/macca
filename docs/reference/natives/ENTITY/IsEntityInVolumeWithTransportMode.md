---
name: IsEntityInVolumeWithTransportMode
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityInVolumeWithTransportMode

Checks an entity against a volume ID using the selected transport mode.

```lua
IsEntityInVolumeWithTransportMode(entity: Entity, volumeId: integer, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `volumeId` (integer): Valid volume ID.
- `transportMode` (integer): Transport handling mode, zero by default.

## Returns

True if the entity lies inside the volume under the selected transport mode.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityInVolumeWithTransportMode(PlayerPedId(), 0, 0))
```
