---
name: SetCanAdjustGroundClearance
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetCanAdjustGroundClearance

Controls whether the vehicle's ground clearance can be adjusted.

```lua
SetCanAdjustGroundClearance(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `enabled` (boolean): Enables the behaviour described here. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a parked car nobody uses: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetCanAdjustGroundClearance(GetVehiclePedIsUsing(PlayerPedId()), true)
```
