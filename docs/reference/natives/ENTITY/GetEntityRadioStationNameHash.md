---
name: GetEntityRadioStationNameHash
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityRadioStationNameHash

Reads the name hash of the entity's radio station. Returns zero when no station is available.

```lua
GetEntityRadioStationNameHash(entity: Entity): Hash
```

## Parameters

- `entity` (Entity): Entity in the world.

## Returns

The hash of the entity's radio station name, or 0 if no station is available.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityRadioStationNameHash(PlayerPedId()))
```
