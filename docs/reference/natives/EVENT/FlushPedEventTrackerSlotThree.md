---
name: FlushPedEventTrackerSlotThree
kind: native
category: EVENT
status: stable
confidence: strong
---

# FlushPedEventTrackerSlotThree

Clears the history in the fourth tracker slot.

```lua
FlushPedEventTrackerSlotThree(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
FlushPedEventTrackerSlotThree(PlayerPedId())
```
