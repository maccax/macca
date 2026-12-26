---
name: GetVehicleDirtLevel
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleDirtLevel

Tells how dirty a vehicle is.

```lua
GetVehicleDirtLevel(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): The vehicle.

## Returns

From 0 (clean) to 15, as in the previous game.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. SetVehicleDirtLevel is the game's own and takes 0 to 1: divide by 15. Seen in game on 505 vehicles on 26/12/2026.

## Example

```lua
SetVehicleDirtLevel(vehicle, GetVehicleDirtLevel(vehicle) / 15 * 0.5) -- half as dirty
```
