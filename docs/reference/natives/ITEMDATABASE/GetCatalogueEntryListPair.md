---
name: GetCatalogueEntryListPair
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# GetCatalogueEntryListPair

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordKey: key of the record to look up
-- reserved: reserved argument, pass zero
print(GetCatalogueEntryListPair(recordKey, reserved))
```
