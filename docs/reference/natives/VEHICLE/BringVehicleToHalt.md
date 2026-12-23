---
name: BringVehicleToHalt
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# BringVehicleToHalt

Brakes a vehicle until it stops.

```lua
BringVehicleToHalt(vehicle: Vehicle, distance: number, duration: integer, controlVertical: boolean, haltOption: boolean = false): void
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.
- `distance` (number): Over how many metres to brake.
- `duration` (integer): How long to hold it stopped, in seconds as in the previous game (not measured); -1: no limit. 0 does nothing.
- `controlVertical` (boolean): true also holds its vertical speed.
- `haltOption` (boolean): Unknown; false in game.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026 in races. StopBringingVehicleToHalt lets it go before the end.

## Example

```lua
-- The car of the player brakes over 20 metres, then is free again.
local car = GetVehiclePedIsUsing(PlayerPedId())
BringVehicleToHalt(car, 20.0, 3, false, false)
Wait(3000)
StopBringingVehicleToHalt(car)
```

See also: StopBringingVehicleToHalt, SetVehicleForwardSpeed
