---
name: GetInventoryRootItemGuid
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# GetInventoryRootItemGuid

Writes the root item's 16-byte identifier when the inventory and root entry exist. Failure leaves the output intact.

```lua
GetInventoryRootItemGuid(inventoryId: uint32, itemGuid: output buffer): void
```

## Parameters

- `inventoryId` (uint32): Identifies the inventory to use. Unsigned integer input. Its valid application range is unresolved.
- `itemGuid` (output buffer): Writable 16-byte root item identifier. A failed lookup leaves the buffer intact.

## Returns

No return value.

## Notes

Wait for a verified binding before invoking it.
