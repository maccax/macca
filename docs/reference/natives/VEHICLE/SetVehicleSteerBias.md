---
name: SetVehicleSteerBias
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleSteerBias

Sets the vehicle's steering bias.

```lua
SetVehicleSteerBias(vehicle: Vehicle, steeringBias: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `steeringBias` (number): Signed steering correction. Its full range is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a parked car nobody uses: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetVehicleSteerBias(GetVehiclePedIsUsing(PlayerPedId()), 1.0)
```
