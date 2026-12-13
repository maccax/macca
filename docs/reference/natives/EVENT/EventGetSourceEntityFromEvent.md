---
name: EventGetSourceEntityFromEvent
kind: native
category: EVENT
status: experimental
confidence: strong
---

# EventGetSourceEntityFromEvent

Resolves the source entity stored in a ped's event history.

```lua
EventGetSourceEntityFromEvent(ped: Ped, historyType: integer, historyBank: integer, trackerSlot: integer): Entity
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `historyType` (integer): Event index within the history bank.
- `historyBank` (integer): Index of the event-history bank inside the tracker. Accepted range is unresolved.
- `trackerSlot` (integer): Tracker slot on the ped. The four slots are numbered 0 through 3.

## Returns

Source entity, or zero if the record or source is unavailable.
