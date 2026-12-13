---
name: Unnamed_13984
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_13984

Returns a 16-byte identifier stored on an inventory entry, or a zero record if unavailable.

```lua
Unnamed_13984(inventoryId: integer, entryKey: integer): opaque record
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.
- `entryKey` (integer): Lookup key for an entry in the selected collection.

## Returns

Returns a 16-byte identifier stored on an inventory entry, or a zero record if unavailable.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_13984` is a placeholder. An idea? Open an issue.
