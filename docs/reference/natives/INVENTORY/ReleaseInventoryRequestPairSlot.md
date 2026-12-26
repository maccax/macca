---
name: ReleaseInventoryRequestPairSlot
kind: native
category: INVENTORY
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseInventoryRequestPairSlot(0)
```
