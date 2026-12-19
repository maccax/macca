---
name: SetBoatLowLodAnchorDistance
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetBoatLowLodAnchorDistance

Sets the anchor distance used by a boat at low detail.

```lua
SetBoatLowLodAnchorDistance(vehicle: Vehicle, distance: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `distance` (number): Distance requested by the operation, in world distance units.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetBoatLowLodAnchorDistance(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```
