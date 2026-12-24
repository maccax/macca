---
name: DetachVehicleFromCarrierSlot
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DetachVehicleFromCarrierSlot

Requests release of the vehicle from its carrier slot.

```lua
DetachVehicleFromCarrierSlot(load: Entity): void
```

## Parameters

- `load` (Entity): Vehicle to carry.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- load: a vehicle carried by another one.
DetachVehicleFromCarrierSlot(load)
```
