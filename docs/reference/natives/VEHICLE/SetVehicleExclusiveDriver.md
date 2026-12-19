---
name: SetVehicleExclusiveDriver
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleExclusiveDriver

Designates an exclusive driver for the vehicle.

```lua
SetVehicleExclusiveDriver(vehicle: Vehicle, driver: Ped, driverIndex: integer = 0): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `driver` (Ped): Character designated as the driver.
- `driverIndex` (integer): Index for the driver assignment. Zero has been observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleExclusiveDriver(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId())
```

See also: ClearVehicleExclusiveDrivers
