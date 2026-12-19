---
name: HasNitrous
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# HasNitrous

Tests whether a vehicle has nitrous equipment fitted.

```lua
HasNitrous(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.

## Returns

True if the vehicle has nitrous fitted.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasNitrous(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: SetVehicleMod, SetNitrousLevel
