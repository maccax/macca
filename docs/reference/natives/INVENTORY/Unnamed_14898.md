---
name: Unnamed_14898
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# Unnamed_14898

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Processes an inventory request in the active context and reports success.

```lua
Unnamed_14898(inventoryId: integer, selector: integer, descriptor: int64): boolean
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.
- `selector` (integer): Selects a variant or field for this operation.
- `descriptor` (int64): Eight-byte managed reference tied to the active context and passed by value.

## Returns

The outcome of the test described here.

## Notes

A complete Lua binding is unavailable.

See also: InventoryGetInventoryIdFromPed

Nobody knows its real name yet: `Unnamed_14898` is a placeholder. An idea? Open an issue.
