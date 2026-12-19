---
name: SetVehicleAiCanUseExclusiveSeats
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleAiCanUseExclusiveSeats

Controls whether AI occupants can use exclusive seats.

```lua
SetVehicleAiCanUseExclusiveSeats(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleAiCanUseExclusiveSeats(GetVehiclePedIsUsing(PlayerPedId()), true)
```
