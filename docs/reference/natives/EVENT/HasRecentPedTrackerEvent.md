---
name: HasRecentPedTrackerEvent
kind: native
category: EVENT
status: experimental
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
- `historyBank` (integer): Index of the event-history bank inside the tracker. Accepted range is unresolved.

## Returns

True while the event timestamp plus the window is later than the current clock.
