---
name: IsEntityInVolumeShape
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityInVolumeShape

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks an entity in a volume using its shape handle and transport mode.

```lua
IsEntityInVolumeShape(entity: Entity, volume: integer, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `volume` (integer): Existing volume handle.
- `transportMode` (integer): Transport handling mode, zero by default.

## Returns

Checks an entity in a volume using its shape handle and transport mode.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volume: existing volume handle
-- transportMode: transport handling mode, zero by default
print(IsEntityInVolumeShape(PlayerPedId(), volume, transportMode))
```
