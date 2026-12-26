---
name: SetFishingBait
kind: native
category: TASK
status: stable
confidence: strong
---

# SetFishingBait

Sets the bait used in a fishing interaction.

```lua
SetFishingBait(ped: Ped, baitSlot: integer, baitId64: int64): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `baitSlot` (integer): Bait slot selector. Slots 0 and 1 follow distinct update paths.
- `baitId64` (int64): Opaque 64-bit bait value preserved by the task. Its source and full format are not confirmed yet.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. Slots 0 and 1 follow different bait update paths. The bait value is carried in one 64-bit word. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetFishingBait(PlayerPedId(), 0, 0))
```
