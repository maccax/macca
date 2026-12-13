---
name: AddToClockTime
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# AddToClockTime

Advances the game clock by the supplied time interval.

```lua
AddToClockTime(hours: integer, minutes: integer, seconds: integer): void
```

## Parameters

- `hours` (integer): Signed interval in the indicated time unit to add to the game clock. Observed examples include 0.
- `minutes` (integer): Signed interval in the indicated time unit to add to the game clock. Observed examples include 15, 0.
- `seconds` (integer): Signed interval in the indicated time unit to add to the game clock. Observed examples include 0.

## Returns

No direct return value.

## Notes

Client only.

See also: SetClockDate, PauseClock, AdvanceClockTimeTo, SetMillisecondsPerGameMinute
