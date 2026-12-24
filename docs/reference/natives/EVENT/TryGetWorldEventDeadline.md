---
name: TryGetWorldEventDeadline
kind: native
category: EVENT
status: stable
confidence: verified
---

# TryGetWorldEventDeadline

Reads the saved deadline of an event.

```lua
TryGetWorldEventDeadline(eventId: integer): (boolean, integer)
```

## Parameters

- `eventId` (integer): Event key to look up.

## Returns

- `found` (boolean): True when the game found it.
- `deadline` (integer): The deadline.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, deadline = TryGetWorldEventDeadline(0)
print(found, deadline)
```
