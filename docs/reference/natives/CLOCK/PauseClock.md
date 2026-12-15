---
name: PauseClock
kind: native
category: CLOCK
status: stable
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

Client only. Used by macca-world to hold the shared time between two server updates.

## Example

```lua
PauseClock(true) -- the clock stops; PauseClock(false) lets it run again
```

See also: AddToClockTime, SetClockDate, AdvanceClockTimeTo, SetMillisecondsPerGameMinute
