---
name: SetBoatRemainsAnchoredWhilePlayerIsDriver
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetBoatRemainsAnchoredWhilePlayerIsDriver

Controls whether a boat remains anchored while the player is driving.

```lua
SetBoatRemainsAnchoredWhilePlayerIsDriver(vehicle: Vehicle, anchored: boolean, anchorOption: boolean = false): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `anchored` (boolean): Holds the boat at anchor. Accepts true or false.
- `anchorOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetBoatRemainsAnchoredWhilePlayerIsDriver(GetVehiclePedIsUsing(PlayerPedId()), true, true)
```
