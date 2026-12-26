---
name: CreateInventoryRequestSlot
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# CreateInventoryRequestSlot

Prepares a request using six references. Returns a slot from 0 to 19 or -1 on failure.

```lua
CreateInventoryRequestSlot(inventoryId: integer, requestPartA: int64, requestPartB: int64, requestPartC: int64, requestPartD: int64, requestPartE: int64, requestPartF: int64): integer
```

## Parameters

- `inventoryId` (integer): Existing inventory ID.
- `requestPartA` (int64): Non-null managed reference to request part A. Contents unknown.
- `requestPartB` (int64): Non-null managed reference to request part B. Contents unknown.
- `requestPartC` (int64): Non-null managed reference to request part C. Contents unknown.
- `requestPartD` (int64): Non-null managed reference to request part D. Contents unknown.
- `requestPartE` (int64): Non-null managed reference to request part E. Contents unknown.
- `requestPartF` (int64): Non-null managed reference to request part F. Contents unknown.

## Returns

The prepared request's slot from 0 to 19, or -1 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateInventoryRequestSlot(0, 0, 0, 0, 0, 0, 0))
```
