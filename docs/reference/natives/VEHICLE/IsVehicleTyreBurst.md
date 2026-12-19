---
name: IsVehicleTyreBurst
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleTyreBurst

Checks whether the selected tyre is burst or, if requested, completely flat.

```lua
IsVehicleTyreBurst(vehicle: Vehicle, wheelIndex: integer, completely: boolean): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `wheelIndex` (integer): Wheel index from 0 to 7, for a wheel fitted to the vehicle.
- `completely` (boolean): True requires zero, false checks for a value strictly below 1000.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleTyreBurst(GetVehiclePedIsUsing(PlayerPedId()), 0, true))
```
