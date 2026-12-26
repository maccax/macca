---
name: RequestVehicleConfiguration
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RequestVehicleConfiguration

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reserves a temporary request for a saved vehicle configuration.

```lua
RequestVehicleConfiguration(snapshotId: integer): uint32
```

## Parameters

- `snapshotId` (integer): ID of a saved configuration.

## Returns

Reserves a temporary request for a saved vehicle configuration.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestVehicleConfiguration(snapshotId)
```
