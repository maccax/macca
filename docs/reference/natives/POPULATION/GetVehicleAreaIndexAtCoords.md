---
name: GetVehicleAreaIndexAtCoords
kind: native
category: POPULATION
status: experimental
confidence: strong
---

# GetVehicleAreaIndexAtCoords

Returns the vehicle area index at the position or -1 if no area qualifies.

```lua
GetVehicleAreaIndexAtCoords(position: vector3, alternate: boolean): integer
```

## Parameters

- `position` (vector3): Reference position in world coordinates.
- `alternate` (boolean): Search option, both values observed. Effect on elevation not confirmed yet.

## Returns

Returns the vehicle area index at the position or -1 if no area qualifies.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetVehicleAreaIndexAtCoords(GetEntityCoords(PlayerPedId()), true))
```
