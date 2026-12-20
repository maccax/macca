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

From 0 (clean) to 1, as SetVehicleDirtLevel takes it in the game.

## Notes

Client only. The previous game goes from 0 to 15. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetVehicleDirtLevel(vehicle, GetVehicleDirtLevel(vehicle) * 0.5)
```

See also: SetVehicleDirtLevel, WashDecalsFromVehicle
