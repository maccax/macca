---
name: TryGetWorldEventDeadline
kind: native
category: EVENT
status: experimental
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

Experimental client call.
