---
name: ReleaseInventoryRequestPairSlot
kind: native
category: INVENTORY
status: experimental
confidence: verified
---

# ReleaseInventoryRequestPairSlot

Releases an occupied pair slot. Ignores invalid indices and empty slots.

```lua
ReleaseInventoryRequestPairSlot(requestSlot: integer): void
```

## Parameters

- `requestSlot` (integer): Assigned slot, zero or one.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReleaseInventoryRequestPairSlot(requestSlot)
```
