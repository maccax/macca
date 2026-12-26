---
name: HasRecentPedTrackerEvent
kind: native
category: EVENT
status: stable
confidence: strong
---

# HasRecentPedTrackerEvent

Tests the age of an event in the ped's fourth tracker.

```lua
HasRecentPedTrackerEvent(ped: Ped, historyType: integer, timeWindow: number, historyBank: integer): boolean
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `historyType` (integer): Event index within the history bank.
- `timeWindow` (number): Positive duration in the event clock's units.
- `historyBank` (integer): Index of the event-history bank inside the tracker. Which values are valid is not known yet.

## Returns

True while the event timestamp plus the window is later than the current clock.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasRecentPedTrackerEvent(PlayerPedId(), 0, 1.0, 0))
```
