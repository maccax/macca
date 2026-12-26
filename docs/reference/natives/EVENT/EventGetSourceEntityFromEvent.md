---
name: EventGetSourceEntityFromEvent
kind: native
category: EVENT
status: stable
confidence: strong
---

# EventGetSourceEntityFromEvent

Returns the entity recorded for this event, or zero if the reference is missing or expired. Use a defined type from 0 to 700, bank 0 or 1 and slot 0 to 3.

```lua
EventGetSourceEntityFromEvent(ped: Ped, historyType: integer, historyBank: integer, trackerSlot: integer): Entity
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `historyType` (integer): Event index within the history bank.
- `historyBank` (integer): Index of the event-history bank inside the tracker. Which values are valid is not known yet.
- `trackerSlot` (integer): Tracker slot on the ped. The four slots are numbered 0 through 3.

## Returns

Source entity, or zero if the record or source is unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(EventGetSourceEntityFromEvent(PlayerPedId(), 0, 0, 0))
```
