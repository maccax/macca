---
name: GetCatalogueEntryListPair
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# GetCatalogueEntryListPair

Reads a catalogue record with two views of lists of eight-byte entries.

```lua
GetCatalogueEntryListPair(recordKey: Hash, reserved: integer): (boolean, bytes[40])
```

## Parameters

- `recordKey` (Hash): Key of the record to look up.
- `reserved` (integer): Reserved argument, pass zero.

## Returns

- `result` (boolean): Reads a catalogue record with two views of lists of eight-byte entries.
- `listsOut` (bytes[40]): Receives the header and both list views.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, listsOut = GetCatalogueEntryListPair(recordKey, 0)
print(result, listsOut)
```
