---
name: SetBoatAnchor
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetBoatAnchor

Controls whether the boat is anchored.

```lua
SetBoatAnchor(vehicle: Vehicle, anchored: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `anchored` (boolean): Holds the boat at anchor. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetBoatAnchor(GetVehiclePedIsUsing(PlayerPedId()), true)
```
