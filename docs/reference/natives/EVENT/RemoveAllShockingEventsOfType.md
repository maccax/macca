---
name: RemoveAllShockingEventsOfType
kind: native
category: EVENT
status: stable
confidence: strong
---

# RemoveAllShockingEventsOfType

Removes eligible shocking events matching one ordinal.

```lua
RemoveAllShockingEventsOfType(eventOrdinal: integer, restrictOwner: boolean): void
```

## Parameters

- `eventOrdinal` (integer): Internal event ordinal used by this operation.
- `restrictOwner` (boolean): True also checks the entry's ownership before removal.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAllShockingEventsOfType(0, true)
```
