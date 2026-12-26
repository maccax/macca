---
name: IsPedTryingToEnterVehicle
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedTryingToEnterVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the ped is trying to enter this vehicle.

```lua
IsPedTryingToEnterVehicle(ped: Ped, vehicle: Vehicle): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `vehicle` (Vehicle): Vehicle in the world.

## Returns

Checks whether the ped is trying to enter this vehicle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsPedTryingToEnterVehicle(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId())))
```
