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
GetVehicleTypeTags(vehicleTypeId: int64): table
```

## Parameters

- `vehicleTypeId` (int64): Long vehicle type identifier.

## Returns

- `result` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
for _, tag in ipairs(GetVehicleTypeTags('0x...')) do print(tag) end
```
