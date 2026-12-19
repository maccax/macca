---
name: IsPedInVehicle
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedInVehicle

Checks occupancy of a specific vehicle. If the ped has no current vehicle, the switches can extend the lookup to a target vehicle.

```lua
IsPedInVehicle(ped: Ped, vehicle: Vehicle, includeTargetA: boolean, includeTargetB: boolean, invertFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle being tested or entered. Use a current vehicle handle.
- `includeTargetA` (boolean): If no vehicle is occupied, also check the primary transport target. This branch takes precedence over the secondary lookup. Observed values include false, true.
- `includeTargetB` (boolean): If no vehicle is occupied and the first switch is off, check a secondary transport target. The corresponding task states are unresolved. Observed values include false, true.
- `invertFilter` (boolean): Reverses the filter applied by the target lookup. Its effect during entry or exit remains unconfirmed. Observed values include false, true.

## Returns

true if the occupied vehicle or one of the selected fallback targets matches vehicle.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedInVehicle(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), true, true, true))
```

See also: IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, GetVehiclePedIsEntering, IsPedSittingInVehicle
