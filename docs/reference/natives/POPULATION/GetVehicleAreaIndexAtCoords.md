---
name: GetVehicleAreaIndexAtCoords
kind: native
category: POPULATION
status: stable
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

The vehicle area index at that position, or -1 if no area qualifies.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleAreaIndexAtCoords(GetEntityCoords(PlayerPedId()), true))
```
