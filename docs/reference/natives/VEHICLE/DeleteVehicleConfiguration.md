---
name: DeleteVehicleConfiguration
kind: native
category: VEHICLE
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DeleteVehicleConfiguration(0)
```
