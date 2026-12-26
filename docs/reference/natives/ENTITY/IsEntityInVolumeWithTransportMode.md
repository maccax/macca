---
name: IsEntityInVolumeWithTransportMode
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityInVolumeWithTransportMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks an entity against a volume ID using the selected transport mode.

```lua
IsEntityInVolumeWithTransportMode(entity: Entity, volumeId: integer, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `volumeId` (integer): Valid volume ID.
- `transportMode` (integer): Transport handling mode, zero by default.

## Returns

Checks an entity against a volume ID using the selected transport mode.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: valid volume ID
-- transportMode: transport handling mode, zero by default
print(IsEntityInVolumeWithTransportMode(PlayerPedId(), volumeId, transportMode))
```
