---
name: IsShockingEventActive
kind: native
category: EVENT
status: stable
confidence: verified
---

# IsShockingEventActive

Checks whether the specified shocking event is still active.

```lua
IsShockingEventActive(eventId: integer): boolean
```

## Parameters

- `eventId` (integer): Identifier of the event instance.

## Returns

Boolean.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsShockingEventActive(0))
```
