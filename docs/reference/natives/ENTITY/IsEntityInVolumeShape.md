---
name: IsEntityInVolumeShape
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityInVolumeShape

Checks an entity in a volume using its shape handle and transport mode.

```lua
IsEntityInVolumeShape(entity: Entity, volume: integer, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `volume` (integer): Existing volume handle.
- `transportMode` (integer): Transport handling mode, zero by default.

## Returns

True if the entity is inside the specified shape under the selected transport mode.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityInVolumeShape(PlayerPedId(), 0, 0))
```
