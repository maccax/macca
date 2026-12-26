---
name: RequestVehicleMountRelease
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RequestVehicleMountRelease

Requests release of the carrier mounts. The second vehicle must exist and does not select the load.

```lua
RequestVehicleMountRelease(carrier: Entity, load: Entity): void
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.
- `load` (Entity): Vehicle to carry.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- carrier, cargo: two vehicles, the second one on the first
RequestVehicleMountRelease(carrier, cargo)
```
