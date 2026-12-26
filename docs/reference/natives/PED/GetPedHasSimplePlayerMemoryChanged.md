---
name: GetPedHasSimplePlayerMemoryChanged
kind: native
category: PED
status: experimental
confidence: verified
---

# GetPedHasSimplePlayerMemoryChanged

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the selected player-memory entry changed within the time window.

```lua
GetPedHasSimplePlayerMemoryChanged(ped: Ped, memoryId: integer, windowMs: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `memoryId` (integer): Player-memory event index. The time-window lookup accepts 0 through 70 inclusive. Seen in the game: 15, 21, 44.
- `windowMs` (uint32): Look-back interval in milliseconds. Seen in the game: 3000, 4000, 5000, 10000, 15000.

## Returns

true if the selected memory has a nonzero timestamp within the requested window.

## Notes

Client only.

See also: GetPedHasInteractedWithPlayer, PedSetSimplePlayerMemory
