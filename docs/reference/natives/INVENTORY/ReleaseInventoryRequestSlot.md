---
name: ReleaseInventoryRequestSlot
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# ReleaseInventoryRequestSlot

Releases an active inventory slot. Only slots 0 to 19 enter the release path.

```lua
ReleaseInventoryRequestSlot(slot: uint32): void
```

## Parameters

- `slot` (uint32): Active slot from zero to nineteen owned by the caller.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseInventoryRequestSlot(0)
```
