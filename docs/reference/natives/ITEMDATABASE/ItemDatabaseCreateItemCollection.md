---
name: ItemDatabaseCreateItemCollection
kind: native
category: ITEMDATABASE
status: experimental
confidence: guess
---

# ItemDatabaseCreateItemCollection

Creates a catalogue collection by applying a structured filter.

```lua
ItemDatabaseCreateItemCollection(catalogueFilter: bytes[48], filterFlags: bytes[8], lastFlag: boolean, outCount: out<int32>, filterSelector: integer, collectionMode: integer): integer
```

## Parameters

- `catalogueFilter` (bytes[48]): Six consecutive eight-byte filter fields supplied by value. The meaning of every field is unresolved.
- `filterFlags` (bytes[8]): Eight packed flag bytes. They select the first eight filter bits. Individual names are unknown.
- `lastFlag` (boolean): Ninth filter switch, selecting bit 8 when set. Its filter category is unknown.
- `outCount` (out<int32>): Writable 32-bit result for the number of matching entries. Read it after successful collection creation.
- `filterSelector` (integer): Additional 32-bit selector carried into the filter. Its valid keys are unknown.
- `collectionMode` (integer): A mode of 1 sets an extra collection flag. Other values clear it. Its gameplay effect is unresolved.

## Returns

A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- ItemDatabaseCreateItemCollection requires a typed game binding.
-- A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use.
```

See also: ItemDatabaseReleaseItemCollection, ItemDatabaseGetComponentItem
