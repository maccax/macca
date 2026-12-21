---
name: AttachVehicleToAvailableMount
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# AttachVehicleToAvailableMount

Looks for a compatible mount to link the two vehicles.

```lua
AttachVehicleToAvailableMount(carrier: Entity, load: Entity): void
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.
- `load` (Entity): Vehicle to carry.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AttachVehicleToAvailableMount(carrier, load)
```
