---
name: Unnamed_14545
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# Unnamed_14545

Builds a second form of inventory item query and copies the resulting data to caller-owned storage.

```lua
Unnamed_14545(inventoryId: integer, itemKey: integer, selector: integer, result: output pointer): boolean
```

## Parameters

- `inventoryId` (integer): 32-bit integer. Its domain is unconfirmed.
- `itemKey` (integer): 32-bit integer. Its domain is unconfirmed.
- `selector` (integer): 32-bit integer. Its domain is unconfirmed.
- `result` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14545` is a placeholder. An idea? Open an issue.
