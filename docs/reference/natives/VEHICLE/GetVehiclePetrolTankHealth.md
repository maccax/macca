---
name: GetVehiclePetrolTankHealth
kind: native
category: VEHICLE
status: stable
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

Client only. The tank health fraction is computed as one minus the damage value. Seen in game on 20/12/2026: from 0 to 1, 1 for a new vehicle.

## Example

```lua
print(GetVehiclePetrolTankHealth(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: SetVehiclePetrolTankHealth
