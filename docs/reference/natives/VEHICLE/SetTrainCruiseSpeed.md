---
name: SetTrainCruiseSpeed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetTrainCruiseSpeed

Sets the train's requested cruise speed.

```lua
SetTrainCruiseSpeed(vehicle: Vehicle, speed: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTrainCruiseSpeed(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```
