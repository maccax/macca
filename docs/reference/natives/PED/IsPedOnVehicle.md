---
name: IsPedOnVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedOnVehicle

Checks whether the ped is on a vehicle.

```lua
IsPedOnVehicle(ped: Ped, vehicleFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicleFilter` (boolean): Additional vehicle filter switch. The effect of each state is unresolved. Observed values include false, true.

## Returns

true if the ped is on a vehicle, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedOnVehicle(PlayerPedId(), true))
```

See also: IsPedInVehicle, IsPedOnSpecificVehicle
