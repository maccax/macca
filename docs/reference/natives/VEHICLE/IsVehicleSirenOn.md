---
name: IsVehicleSirenOn
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleSirenOn

Checks whether the vehicle siren is switched on. Its sound may be muted.

```lua
IsVehicleSirenOn(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose siren state to check.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleSirenOn(GetVehiclePedIsUsing(PlayerPedId())))
```
