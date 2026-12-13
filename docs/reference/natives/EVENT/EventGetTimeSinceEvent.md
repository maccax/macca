---
name: EventGetTimeSinceEvent
kind: native
category: EVENT
status: experimental
confidence: strong
---

# EventGetTimeSinceEvent

Measures elapsed game-clock time since a tracked event.

```lua
EventGetTimeSinceEvent(ped: Ped, historyType: integer, historyBank: integer, trackerSlot: integer): integer
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `historyType` (integer): Event index within the history bank.
- `historyBank` (integer): Index of the event-history bank inside the tracker. Accepted range is unresolved.
- `trackerSlot` (integer): Tracker slot on the ped. The four slots are numbered 0 through 3.

## Returns

Elapsed clock units, or −1 if the timestamp is unavailable.
