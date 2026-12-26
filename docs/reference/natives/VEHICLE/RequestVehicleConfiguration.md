---
name: RequestVehicleConfiguration
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RequestVehicleConfiguration

Reserves a temporary request for a saved vehicle configuration.

```lua
RequestVehicleConfiguration(snapshotId: integer): uint32
```

## Parameters

- `snapshotId` (integer): ID of a saved configuration.

## Returns

The reservation result for the temporary vehicle configuration request.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RequestVehicleConfiguration(0))
```
