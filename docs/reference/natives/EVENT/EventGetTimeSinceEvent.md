---
name: EventGetTimeSinceEvent
kind: native
category: EVENT
status: stable
confidence: strong
---

# EventGetTimeSinceEvent

Returns elapsed game time in milliseconds, or -1 without a valid timestamp. Use a defined type from 1 to 700, bank 0 or 1 and slot 0 to 3.

```lua
EventGetTimeSinceEvent(ped: Ped, historyType: integer, historyBank: integer, trackerSlot: integer): integer
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `historyType` (integer): Event index within the history bank.
- `historyBank` (integer): Index of the event-history bank inside the tracker. Which values are valid is not known yet.
- `trackerSlot` (integer): Tracker slot on the ped. The four slots are numbered 0 through 3.

## Returns

Elapsed clock units, or -1 if the timestamp is unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(EventGetTimeSinceEvent(PlayerPedId(), 0, 0, 0))
```
