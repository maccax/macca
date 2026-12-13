---
name: IsInventoryEntryOfType
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# IsInventoryEntryOfType

Tests whether the selected inventory entry implements the supplied type.

```lua
IsInventoryEntryOfType(inventoryId: integer, entryKey: integer, typeKey: Hash): boolean
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.
- `entryKey` (integer): Lookup key for an entry in the selected collection.
- `typeKey` (Hash): 32-bit key. The recognized set is unresolved. Observed values: 0xA9CC1A47.

## Returns

The outcome of the test described here.
