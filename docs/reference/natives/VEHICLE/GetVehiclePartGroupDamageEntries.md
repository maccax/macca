---
name: GetVehiclePartGroupDamageEntries
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehiclePartGroupDamageEntries

Collects vehicle part-group data into a managed output for the supplied part-group hash.

```lua
GetVehiclePartGroupDamageEntries(vehicle: Vehicle, partGroupHash: Hash): (boolean, table)
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `partGroupHash` (Hash): 32-bit name hash.

## Returns

- `any` (boolean): True when the list is not empty.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local any, entries = GetVehiclePartGroupDamageEntries(vehicle, partGroupHash)
print(any, #entries)
```
