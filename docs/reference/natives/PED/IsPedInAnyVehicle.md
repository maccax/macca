---
name: IsPedInAnyVehicle
kind: native
category: PED
status: stable
confidence: verified
---

# IsPedInAnyVehicle

Checks whether the ped occupies a vehicle, optionally including target vehicles.

```lua
IsPedInAnyVehicle(ped: Ped, includeTargetA: boolean = false, includeTargetB: boolean = false, invertFilter: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `includeTargetA` (boolean): If no vehicle is occupied, also check the primary transport target. This branch takes precedence over the secondary lookup. Observed values include false, true. Default is false.
- `includeTargetB` (boolean): If no vehicle is occupied and the first switch is off, check a secondary transport target. The corresponding task states are unresolved. Observed values include false, true. Default is false.
- `invertFilter` (boolean): Reverses the filter applied by the target lookup. Its effect during entry or exit remains unconfirmed. Observed values include false, true. Default is false.

## Returns

true if the ped occupies a vehicle or matches one of the selected transport targets, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedInAnyVehicle(PlayerPedId()))
```

See also: IsPedInVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, GetVehiclePedIsEntering, IsPedSittingInVehicle
