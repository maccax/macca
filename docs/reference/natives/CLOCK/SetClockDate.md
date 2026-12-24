---
name: SetClockDate
kind: native
category: CLOCK
status: stable
confidence: strong
---

# SetClockDate

Sets the game calendar date. January is represented by month zero.

```lua
SetClockDate(day: integer, month: integer, year: integer): void
```

## Parameters

- `day` (integer): Day of the month, starting at 1. Use a valid day for the chosen month and year.
- `month` (integer): Zero-based month, 0 for January through 11 for December.
- `year` (integer): Calendar year from 1970 through 2499 inclusive.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 24 December 2026: January is month 0.
SetClockDate(24, 11, 2026)
```

See also: AddToClockTime, PauseClock, AdvanceClockTimeTo, SetMillisecondsPerGameMinute
