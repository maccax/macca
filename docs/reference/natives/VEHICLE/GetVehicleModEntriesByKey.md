---
name: GetVehicleModEntriesByKey
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleModEntriesByKey

Copies the vehicle modification entries for the given key and checks whether the collection contains any items.

```lua
GetVehicleModEntriesByKey(recordKey: uint32, record: int64): (boolean, int64)
```

## Parameters

- `recordKey` (uint32): Key used to look up the record. Unsigned integer input. Its valid application range is unresolved.
- `record` (int64): Managed collection reference to initialize before lookup.

## Returns

- `result` (boolean): result
- `record` (int64): record

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, record = GetVehicleModEntriesByKey(0, 0)
print(result, record)
```
