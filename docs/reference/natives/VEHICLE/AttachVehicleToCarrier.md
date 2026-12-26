---
name: AttachVehicleToCarrier
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# AttachVehicleToCarrier

Tries to mount a vehicle on the first compatible carrier slot.

```lua
AttachVehicleToCarrier(vehicle: Vehicle, load: Entity): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `load` (Entity): Compatible vehicle to mount.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- cargo: the vehicle to carry
AttachVehicleToCarrier(GetVehiclePedIsUsing(PlayerPedId()), cargo)
```
