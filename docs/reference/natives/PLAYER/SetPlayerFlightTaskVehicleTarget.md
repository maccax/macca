---
name: SetPlayerFlightTaskVehicleTarget
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetPlayerFlightTaskVehicleTarget

Passes a vehicle target to a player flight task or stores it for later. Returns whether the request was accepted.

```lua
SetPlayerFlightTaskVehicleTarget(player: uint32, flightVehicle: Vehicle, targetOffset: vector3, amount: number, flightValue: number): boolean
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `flightVehicle` (Vehicle): Valid target vehicle.
- `targetOffset` (vector3): Vector associated with the target. Zero becomes (0, 0, 10).
- `amount` (number): Value from 0 to 1.
- `flightValue` (number): Values very close to zero become zero. Otherwise the minimum is 15. Unit unknown.

## Returns

Passes a vehicle target to a player flight task or stores it for later. Returns whether the request was accepted.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function flyTowards(vehicle)
    return SetPlayerFlightTaskVehicleTarget(PlayerId(), vehicle, vector3(0.0, 0.0, 0.0), 1.0, 1.0)
end
```
