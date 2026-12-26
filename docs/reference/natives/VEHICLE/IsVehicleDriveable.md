---
name: IsVehicleDriveable
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsVehicleDriveable

Checks whether the vehicle can still be driven.

```lua
IsVehicleDriveable(vehicle: Vehicle, checkDamage: boolean, checkCondition: boolean): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `checkDamage` (boolean): Enables the first additional vehicle-state test. Its exact damage criterion is not confirmed yet. Accepts true or false.
- `checkCondition` (boolean): Enables a second rejection test after the first check succeeds. Accepts true or false.

## Returns

true if the vehicle can still be driven, otherwise false.

## Notes

Client only. With both checks off, a missing vehicle still gives false. Each switch can independently exclude a vehicle. The specific fault tested by each switch is not confirmed yet. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleDriveable(GetVehiclePedIsUsing(PlayerPedId()), true, true))
```

See also: SetVehicleUndriveable
