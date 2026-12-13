---
name: PauseClock
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# PauseClock

Pauses or resumes progression of the game clock.

```lua
PauseClock(paused: boolean): void
```

## Parameters

- `paused` (boolean): True requests a paused state. False requests resumed operation.

## Returns

No direct return value.

## Notes

Client only.

See also: AddToClockTime, SetClockDate, AdvanceClockTimeTo, SetMillisecondsPerGameMinute
