---
name: IsPedOnSpecificVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedOnSpecificVehicle

Checks whether the ped is on the specified vehicle.

```lua
IsPedOnSpecificVehicle(ped: Ped, vehicle: Vehicle): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle being tested or entered. Use a current vehicle handle.

## Returns

true if the ped is on the specified vehicle, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedOnSpecificVehicle(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId())))
```

See also: IsPedInVehicle, IsPedOnVehicle
