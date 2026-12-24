---
name: AttachVehicleToCarrierSlot
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# AttachVehicleToCarrierSlot

Requests a free carrier slot for the vehicle.

```lua
AttachVehicleToCarrierSlot(load: Entity, carrier: Entity, slotIndex: integer): void
```

## Parameters

- `load` (Entity): Vehicle to carry.
- `carrier` (Entity): Carrier vehicle equipped for this link.
- `slotIndex` (integer): Zero-based carrier slot, or -1 to search for one.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- this car on the first free place of the carrier
local function loadCar(car, carrier)
    AttachVehicleToCarrierSlot(car, carrier, -1)
end
```
