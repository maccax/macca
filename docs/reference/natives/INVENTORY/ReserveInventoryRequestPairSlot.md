---
name: ReserveInventoryRequestPairSlot
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# ReserveInventoryRequestPairSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reserves a slot for a pair of references. Returns zero or one, or minus one on failure.

```lua
ReserveInventoryRequestPairSlot(firstRequest: int64, secondRequest: int64): integer
```

## Parameters

- `firstRequest` (int64): First non-null managed reference to keep.
- `secondRequest` (int64): Second non-null managed reference to keep.

## Returns

Reserves a slot for a pair of references. Returns zero or one, or minus one on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReserveInventoryRequestPairSlot(firstRequest, secondRequest)
```
