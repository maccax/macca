---
name: SetVehicleUndriveable
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleUndriveable

Sets the vehicle's undriveable state.

```lua
SetVehicleUndriveable(vehicle: Vehicle, disabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `disabled` (boolean): Suppresses the behaviour described here. Accepts true or false.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetVehicleUndriveable(GetVehiclePedIsUsing(PlayerPedId()), true)
```
