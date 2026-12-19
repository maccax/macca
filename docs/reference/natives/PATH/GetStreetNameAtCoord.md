---
name: GetStreetNameAtCoord
kind: native
category: PATH
status: stable
confidence: strong
---

# GetStreetNameAtCoord

Writes name keys for the street and the crossing road near the given point.

```lua
GetStreetNameAtCoord(position: vector3, streetKey: Hash = 0): (Hash, Hash)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `streetKey` (Hash): Initial street key. Use zero.

## Returns

- `streetKey` (Hash): Street name key.
- `crossingKey` (Hash): Name key of a second distinct street, if present.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local streetKey, crossingKey = GetStreetNameAtCoord(GetEntityCoords(PlayerPedId()))
print(streetKey, crossingKey)
```
