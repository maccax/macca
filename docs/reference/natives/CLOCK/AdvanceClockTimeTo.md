---
name: AdvanceClockTimeTo
kind: native
category: CLOCK
status: stable
confidence: strong
---

# AdvanceClockTimeTo

Advances the game clock to the specified time of day.

```lua
AdvanceClockTimeTo(hour: integer, minute: integer, second: integer): void
```

## Parameters

- `hour` (integer): Target hour of day, 0-23.
- `minute` (integer): Target minute of day, 0-59.
- `second` (integer): Target second of day, 0-59.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AdvanceClockTimeTo(0, 0, 0)
```

See also: AddToClockTime, SetClockDate, PauseClock, SetMillisecondsPerGameMinute
