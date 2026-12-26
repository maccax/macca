---
name: GetEntityRadioStationNameHash
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityRadioStationNameHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the name hash of the entity's radio station. Returns zero when no station is available.

```lua
GetEntityRadioStationNameHash(entity: Entity): Hash
```

## Parameters

- `entity` (Entity): Entity in the world.

## Returns

Reads the name hash of the entity's radio station. Returns zero when no station is available.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetEntityRadioStationNameHash(PlayerPedId()))
```
