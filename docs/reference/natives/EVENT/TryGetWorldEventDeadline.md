---
name: TryGetWorldEventDeadline
kind: native
category: EVENT
status: stable
confidence: verified
---

# TryGetWorldEventDeadline

Reads a saved deadline for an event identifier. The output is written on success and the boolean reports the lookup result.

```lua
TryGetWorldEventDeadline(eventId: integer): (boolean, integer)
```

## Parameters

- `eventId` (integer): Event key to look up.

## Returns

- `result` (boolean): result
- `deadline` (integer): deadline

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, deadline = TryGetWorldEventDeadline(0)
print(result, deadline)
```
