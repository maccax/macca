---
name: SetVehicleNotStealableAmbiently
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleNotStealableAmbiently

Controls whether ambient characters can steal this vehicle.

```lua
SetVehicleNotStealableAmbiently(vehicle: Vehicle, disabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `disabled` (boolean): Suppresses the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleNotStealableAmbiently(GetVehiclePedIsUsing(PlayerPedId()), true)
```
