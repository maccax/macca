---
name: Unnamed_14898
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_14898

Processes a structured inventory request and reports success. The descriptor must belong to the script runtime.

```lua
Unnamed_14898(inventoryId: integer, selector: integer, descriptor: script reference): boolean
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.
- `selector` (integer): Selects a variant or field for this operation.
- `descriptor` (script reference): Record supplied to the operation. Its complete layout is unresolved.

## Returns

The outcome of the test described here.

## Notes

A complete Lua binding is unavailable.

See also: InventoryGetInventoryIdFromPed

Nobody knows its real name yet: `Unnamed_14898` is a placeholder. An idea? Open an issue.
