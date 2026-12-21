---
name: IsVehicleHandbrakeOn
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleHandbrakeOn

Checks whether the handbrake input is active.

```lua
IsVehicleHandbrakeOn(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether the handbrake input is active.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleHandbrakeOn(GetVehiclePedIsUsing(PlayerPedId())))
```
