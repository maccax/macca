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
GetVehicleModEntriesByKey(recordKey: uint32): (boolean, table)
```

## Parameters

- `recordKey` (uint32): Key used to look up the record. Unsigned integer input. Its valid application range is unresolved.

## Returns

- `any` (boolean): True when the list is not empty.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local any, entries = GetVehicleModEntriesByKey(modHash)
print(any, #entries)
```
