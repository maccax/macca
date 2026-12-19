---
name: ItemDatabaseCreateItemCollection
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# ItemDatabaseCreateItemCollection

Creates a catalogue collection by applying a structured filter.

```lua
ItemDatabaseCreateItemCollection(catalogueFilter: bytes[48], filterFlags: bytes[8], lastFlag: boolean, filterSelector: integer, collectionMode: integer = 0): (integer, integer)
```

## Parameters

- `catalogueFilter` (bytes[48]): Six consecutive eight-byte filter fields supplied by value. The meaning of every field is unresolved.
- `filterFlags` (bytes[8]): Eight packed flag bytes. They select the first eight filter bits. Individual names are unknown.
- `lastFlag` (boolean): Ninth filter switch, selecting bit 8 when set. Its filter category is unknown.
- `filterSelector` (integer): Additional 32-bit selector carried into the filter. Its valid keys are unknown.
- `collectionMode` (integer): A mode of 1 sets an extra collection flag. Other values clear it. Its gameplay effect is unresolved.

## Returns

- `collection` (integer): A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use.
- `outCount` (integer): Entry count in the new collection.

## Notes

Client only.

See also: ItemDatabaseReleaseItemCollection, ItemDatabaseGetComponentItem
