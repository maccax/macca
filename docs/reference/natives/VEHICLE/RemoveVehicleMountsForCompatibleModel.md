---
name: RemoveVehicleMountsForCompatibleModel
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RemoveVehicleMountsForCompatibleModel

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Disables the carrier mounts after checking model compatibility.

```lua
RemoveVehicleMountsForCompatibleModel(carrier: Entity): void
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveVehicleMountsForCompatibleModel(carrier)
```
