---
name: SetVehicleAutomaticallyAttaches
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleAutomaticallyAttaches

Changes automatic vehicle attachment behaviour.

```lua
SetVehicleAutomaticallyAttaches(vehicle: Vehicle, enabled: boolean, attachOption: boolean = false): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.
- `attachOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleAutomaticallyAttaches(GetVehiclePedIsUsing(PlayerPedId()), true, true)
```
