---
name: SetMillisecondsPerGameMinute
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# SetMillisecondsPerGameMinute

Sets the real-time duration of one game minute in milliseconds. Zero leaves the duration unchanged.

```lua
SetMillisecondsPerGameMinute(milliseconds: integer): void
```

## Parameters

- `milliseconds` (integer): Real milliseconds per in-game minute. Use a positive duration. Zero is ignored.

## Returns

No direct return value.

## Notes

Client only.

See also: AddToClockTime, SetClockDate, PauseClock, AdvanceClockTimeTo
