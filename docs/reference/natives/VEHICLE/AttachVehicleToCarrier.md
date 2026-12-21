---
name: AttachVehicleToCarrier
kind: native
category: VEHICLE
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
AttachVehicleToCarrier(vehicle, load)
```
