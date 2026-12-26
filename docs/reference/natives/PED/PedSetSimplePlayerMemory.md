---
name: PedSetSimplePlayerMemory
kind: native
category: PED
status: experimental
confidence: strong
---

# PedSetSimplePlayerMemory

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Records a player-memory event on the ped.

```lua
PedSetSimplePlayerMemory(ped: Ped, memoryId: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `memoryId` (integer): Player-memory event index. The time-window lookup accepts 0 through 70 inclusive. Seen in the game: 42, 44, 45.

## Returns

No return value.

## Notes

Client only.

See also: GetPedHasInteractedWithPlayer, GetPedHasSimplePlayerMemoryChanged
