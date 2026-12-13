---
name: GetVehiclePetrolTankHealth
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetVehiclePetrolTankHealth

Returns the health of the fuel tank.

```lua
GetVehiclePetrolTankHealth(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.

## Returns

The health of the fuel tank.

## Notes

Client only. The tank health fraction is computed as one minus the damage value.

See also: SetVehiclePetrolTankHealth
