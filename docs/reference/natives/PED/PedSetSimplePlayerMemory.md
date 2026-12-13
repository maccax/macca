---
name: PedSetSimplePlayerMemory
kind: native
category: PED
status: experimental
confidence: strong
---

# PedSetSimplePlayerMemory

Records a player-memory event on the ped.

```lua
PedSetSimplePlayerMemory(ped: Ped, memoryId: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `memoryId` (integer): Player-memory event index. The time-window lookup accepts 0 through 70 inclusive. Observed values include 42, 44, 45.

## Returns

No return value.

## Notes

Client only.

See also: GetPedHasInteractedWithPlayer, GetPedHasSimplePlayerMemoryChanged
