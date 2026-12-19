---
name: ResolveSpecialInventoryId
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# ResolveSpecialInventoryId

Resolves a special inventory identifier. The three identifiers from 0xC0000006 to 0xC0000008 pass through unchanged. Unsupported inputs return -1.

```lua
ResolveSpecialInventoryId(inventoryId: uint32): integer
```

## Parameters

- `inventoryId` (uint32): Identifies the inventory or entry to resolve.

## Returns

Signed 32-bit integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ResolveSpecialInventoryId(0))
```
