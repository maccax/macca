---
name: TaskSwapFishingBait
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskSwapFishingBait

Tells the ped to switch fishing bait.

```lua
TaskSwapFishingBait(ped: Ped, baitSlot: integer, baitId64: int64): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `baitSlot` (integer): Bait slot selector. Slots 0 and 1 follow distinct update paths.
- `baitId64` (int64): Opaque 64-bit bait value preserved by the task. Its source and full format are not confirmed yet.

## Returns

No return value.

## Notes

Client only. A 32-bit slot and a separate 64-bit bait value are stored in the task. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskSwapFishingBait(PlayerPedId(), 0, 0)
```
