---
name: ItemDatabaseCreateItemCollection
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseCreateItemCollection

Creates a catalogue collection by applying a structured filter.

```lua
ItemDatabaseCreateItemCollection(catalogueFilter: bytes[48], filterFlags: bytes[8], lastFlag: boolean, filterSelector: integer, collectionMode: integer = 0): (integer, integer)
```

## Parameters

- `catalogueFilter` (bytes[48]): Twelve 32-bit words, little-endian. Word 3: an item category, the second word of ItemDatabaseFillOutItemInfo (0xE1452659: T-shirts and tank tops). Word 6: a type (0xC38FD3EF keeps 1 555 items). Word 7: a tag tested by ItemDatabaseDoesItemHaveTag (0xBA83522E and 0x207EC4AF: the two main characters). The other words: leave them at 0.
- `filterFlags` (bytes[8]): One byte per word 0 to 7: 1 when that word filters, 0 otherwise.
- `lastFlag` (boolean): The same switch for word 8; false.
- `filterSelector` (integer): 0. With 8, nothing is found.
- `collectionMode` (integer): 0.

## Returns

- `collection` (integer): A collection handle in 0 through 4 on success, or -1 on failure. Release successful collections after use.
- `outCount` (integer): Entry count in the new collection.

## Notes

Client only. Seen in game on 22/12/2026, 42 filters, none made the game fall: no filter gives the whole catalogue (27 114 items); word 3 at 0xE1452659, 1 082 items, exactly the T-shirts and tank tops; word 7 at 0xBA83522E, 2 416; word 6 at 0xC38FD3EF, 1 555 (its meaning is not proven). At most five collections at a time (handles 0 to 4): release each one.

## Example

```lua
-- The T-shirts of the catalogue (category 0xE1452659).
local filter = string.pack('<' .. ('I4'):rep(12), 0, 0, 0, 0xE1452659, 0, 0, 0, 0, 0, 0, 0, 0)
local flags = string.pack('<' .. ('B'):rep(8), 0, 0, 0, 1, 0, 0, 0, 0)
local collection, count = ItemDatabaseCreateItemCollection(filter, flags, false, 0)
if collection >= 0 then
    for i = 0, count - 1 do
        local ok, item = ItemDatabaseGetComponentItem(collection, i)
        if ok then print(('%08x'):format(item)) end
    end
    ItemDatabaseReleaseItemCollection(collection)
end
```

See also: ItemDatabaseReleaseItemCollection, ItemDatabaseGetComponentItem
