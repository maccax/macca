---
name: GetInventoryEntryScriptCollection
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryEntryScriptCollection

Builds a script collection from a resolved inventory entry. Zero indicates that no collection was returned.

```lua
GetInventoryEntryScriptCollection(inventoryId: uint32, entryId: uint32): int64
```

## Parameters

- `inventoryId` (uint32): Identifies the inventory or entry to resolve.
- `entryId` (uint32): Identifier of the registry entry.

## Returns

64-bit value. Zero indicates that no collection was returned.

## Notes

Experimental client call.
