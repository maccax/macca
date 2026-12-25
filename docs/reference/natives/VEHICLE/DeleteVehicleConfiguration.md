---
name: DeleteVehicleConfiguration
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# DeleteVehicleConfiguration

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
