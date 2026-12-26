---
name: ReserveInventoryRequestPairSlot
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# ReserveInventoryRequestPairSlot

Reserves a slot for a pair of references. Returns zero or one, or minus one on failure.

```lua
ReserveInventoryRequestPairSlot(firstRequest: int64, secondRequest: int64): integer
```

## Parameters

- `firstRequest` (int64): First non-null managed reference to keep.
- `secondRequest` (int64): Second non-null managed reference to keep.

## Returns

Slot 0 or 1 for the reference pair, or -1 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ReserveInventoryRequestPairSlot(0, 0))
```
