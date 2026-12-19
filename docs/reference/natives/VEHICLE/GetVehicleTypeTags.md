---
name: GetVehicleTypeTags
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleTypeTags

Looks up a vehicle type definition by its 64-bit identifier and updates the caller's managed result.

```lua
GetVehicleTypeTags(vehicleTypeId: int64, result: int64): int64
```

## Parameters

- `vehicleTypeId` (int64): Long vehicle type identifier.
- `result` (int64): Initialized managed collection reference that can be reused or replaced.

## Returns

- `result` (int64): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result = GetVehicleTypeTags(0, 0)
print(result)
```
