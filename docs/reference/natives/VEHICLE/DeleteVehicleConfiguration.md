---
name: DeleteVehicleConfiguration
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# DeleteVehicleConfiguration

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Deletes a stored vehicle configuration.

```lua
DeleteVehicleConfiguration(snapshotId: integer): void
```

## Parameters

- `snapshotId` (integer): Captured configuration ID.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- snapshotId: captured configuration ID
DeleteVehicleConfiguration(snapshotId)
```
