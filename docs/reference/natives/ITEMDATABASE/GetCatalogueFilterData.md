---
name: GetCatalogueFilterData
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# GetCatalogueFilterData

Copies a catalogue filter record and its associated lists.

```lua
GetCatalogueFilterData(itemKey: Hash, reserved: integer): (boolean, bytes[24])
```

## Parameters

- `itemKey` (Hash): Item database key.
- `reserved` (integer): Reserved argument, pass zero.

## Returns

- `result` (boolean): Copies a catalogue filter record and its associated lists.
- `filterOut` (bytes[24]): Output record with managed list references.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, filterOut = GetCatalogueFilterData(itemKey, 0)
print(result, filterOut)
```
