---
name: RemoveAllShockingEventsOfType
kind: native
category: EVENT
status: stable
confidence: strong
---

# RemoveAllShockingEventsOfType

Removes active events of the specified type. With the filter enabled, only events eligible for individual removal are affected.

```lua
RemoveAllShockingEventsOfType(eventOrdinal: integer, requireRemovalFlag: boolean): void
```

## Parameters

- `eventOrdinal` (integer): Internal event ordinal used by this operation.
- `requireRemovalFlag` (boolean): true: only those the game marks as removable.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAllShockingEventsOfType(eventOrdinal, requireRemovalFlag)
```
