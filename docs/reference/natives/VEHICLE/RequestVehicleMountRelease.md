---
name: RequestVehicleMountRelease
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RequestVehicleMountRelease

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
RequestVehicleMountRelease(carrier, load)
```
