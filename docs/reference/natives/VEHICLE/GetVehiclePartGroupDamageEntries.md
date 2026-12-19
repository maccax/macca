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
GetVehiclePartGroupDamageEntries(vehicle: Vehicle, partGroupHash: Hash, result: int64): (boolean, int64)
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `partGroupHash` (Hash): 32-bit name hash.
- `result` (int64): Initialized managed collection reference that can be reused or replaced.

## Returns

- `result` (boolean): result
- `result` (int64): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetVehiclePartGroupDamageEntries(GetVehiclePedIsUsing(PlayerPedId()), partGroupHash, 0)
print(result, result)
```
