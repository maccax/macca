---
name: SetVehicleDoorLatched
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorLatched

Controls the latch of a particular door.

```lua
SetVehicleDoorLatched(vehicle: Vehicle, doorIndex: integer, close: boolean, lock: boolean, latchOption: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `close` (boolean): Requests closure. Accepts true or false.
- `lock` (boolean): Requests locking. Accepts true or false.
- `latchOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleDoorLatched(GetVehiclePedIsUsing(PlayerPedId()), 0, true, true, true)
```
