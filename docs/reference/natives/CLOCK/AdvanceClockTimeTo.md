---
name: AdvanceClockTimeTo
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# AdvanceClockTimeTo

Advances the game clock to the specified time of day.

```lua
AdvanceClockTimeTo(hour: integer, minute: integer, second: integer): void
```

## Parameters

- `hour` (integer): Target hour of day, 0 to 23.
- `minute` (integer): Target minute of day, 0 to 59.
- `second` (integer): Target second of day, 0 to 59.

## Returns

No direct return value.

## Notes

Client only.

See also: AddToClockTime, SetClockDate, PauseClock, SetMillisecondsPerGameMinute
