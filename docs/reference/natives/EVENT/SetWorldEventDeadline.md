---
name: SetWorldEventDeadline
kind: native
category: EVENT
status: experimental
confidence: verified
---

# SetWorldEventDeadline

Registers a timer value for an identifier using the same writer as the relative-deadline request.

```lua
SetWorldEventDeadline(eventId: integer, deadline: integer): void
```

## Parameters

- `eventId` (integer): Key of the event to schedule.
- `deadline` (integer): Absolute deadline using the same time base as the timer.

## Returns

No return value.

## Notes

Experimental client call.
