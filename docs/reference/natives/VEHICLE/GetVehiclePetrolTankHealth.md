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

Client only. The tank health fraction is computed as one minus the damage value. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehiclePetrolTankHealth(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: SetVehiclePetrolTankHealth
