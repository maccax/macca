---
name: SetVehiclePetrolTankHealth
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehiclePetrolTankHealth

Sets the health fraction of the fuel tank.

```lua
SetVehiclePetrolTankHealth(vehicle: Vehicle, health: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `health` (number): Requested fuel-tank health fraction. Use 1 for an undamaged tank.

## Returns

No return value.

## Notes

Client only. A value of 1 corresponds to zero tank damage. A value of 0 corresponds to a damage value of 1.

See also: GetVehiclePetrolTankHealth
