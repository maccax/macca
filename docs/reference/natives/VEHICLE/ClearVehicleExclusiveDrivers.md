---
name: ClearVehicleExclusiveDrivers
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ClearVehicleExclusiveDrivers

Removes the exclusive drivers set by SetVehicleExclusiveDriver: any ped may take the wheel again.

```lua
ClearVehicleExclusiveDrivers(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose exclusive drivers are removed.

## Returns

No return value.

## Notes

Client only. Resets the vehicle's two exclusive-driver slots to the empty handle (131071 each). Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleExclusiveDrivers(GetVehiclePedIsUsing(PlayerPedId()))
```

See also: SetVehicleExclusiveDriver
