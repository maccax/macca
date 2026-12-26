---
name: IsPedTryingToEnterVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedTryingToEnterVehicle

Checks whether the ped is trying to enter this vehicle.

```lua
IsPedTryingToEnterVehicle(ped: Ped, vehicle: Vehicle): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `vehicle` (Vehicle): Vehicle in the world.

## Returns

True if the ped is attempting to enter this vehicle.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedTryingToEnterVehicle(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId())))
```
