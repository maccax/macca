---
name: StopBringingVehicleToHalt
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# StopBringingVehicleToHalt

Cancels BringVehicleToHalt: the vehicle can move again.

```lua
StopBringingVehicleToHalt(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026 in races. Without a stop in progress, nothing happens.

## Example

```lua
-- The car of the player brakes over 20 metres, then is free again.
local car = GetVehiclePedIsUsing(PlayerPedId())
BringVehicleToHalt(car, 20.0, 3, false, false)
Wait(3000)
StopBringingVehicleToHalt(car)
```

See also: BringVehicleToHalt
