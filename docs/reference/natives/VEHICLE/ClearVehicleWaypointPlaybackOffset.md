---
name: ClearVehicleWaypointPlaybackOffset
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ClearVehicleWaypointPlaybackOffset

Clears the offset on the route the vehicle is playing back.

```lua
ClearVehicleWaypointPlaybackOffset(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleWaypointPlaybackOffset(GetVehiclePedIsUsing(PlayerPedId()))
```
