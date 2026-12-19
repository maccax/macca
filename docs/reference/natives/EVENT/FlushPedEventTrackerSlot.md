---
name: FlushPedEventTrackerSlot
kind: native
category: EVENT
status: stable
confidence: strong
---

# FlushPedEventTrackerSlot

Clears one of the ped's four tracker histories.

```lua
FlushPedEventTrackerSlot(ped: Ped, trackerSlot: integer): void
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `trackerSlot` (integer): Tracker slot on the ped. The four slots are numbered 0 through 3.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
FlushPedEventTrackerSlot(PlayerPedId(), 0)
```
