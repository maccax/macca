---
name: RemoveShockingEvent
kind: native
category: EVENT
status: stable
confidence: strong
---

# RemoveShockingEvent

Removes the eligible shocking event identified by its instance ID.

```lua
RemoveShockingEvent(eventId: integer): boolean
```

## Parameters

- `eventId` (integer): Instance identifier returned when the shocking event is created.

## Returns

True when an entry was removed.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RemoveShockingEvent(0))
```
