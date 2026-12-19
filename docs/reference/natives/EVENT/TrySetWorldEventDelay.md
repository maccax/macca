---
name: TrySetWorldEventDelay
kind: native
category: EVENT
status: experimental
confidence: verified
---

# TrySetWorldEventDelay

Requests a deadline for an identifier by adding the duration to the current timer. A conflicting existing entry can make the request fail. Observed intervals suggest milliseconds.

```lua
TrySetWorldEventDelay(eventId: integer, duration: integer): boolean
```

## Parameters

- `eventId` (integer): Event key to schedule.
- `duration` (integer): Delay added to the timer, likely in milliseconds.

## Returns

Boolean.

## Notes

Experimental client call.
