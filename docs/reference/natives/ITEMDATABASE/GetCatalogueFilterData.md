---
name: GetCatalogueFilterData
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# GetCatalogueFilterData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- itemKey: item database key
-- reserved: reserved argument, pass zero
print(GetCatalogueFilterData(itemKey, reserved))
```
