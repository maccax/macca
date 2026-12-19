---
name: SetClockTime
kind: native
category: CLOCK
status: stable
confidence: verified
---

# SetClockTime

Sets the in-game clock to the supplied hour, minute and second.

```lua
SetClockTime(hours: integer, minutes: integer, seconds: integer, prepare: boolean): void
```

## Parameters

- `hours` (integer): Hour from 0 to 23. An invalid component prevents the entire time update.
- `minutes` (integer): Minutes from 0 to 59, with no automatic carry.
- `seconds` (integer): Seconds from 0 to 59. A valid update resets milliseconds to zero.
- `prepare` (boolean): True also reports the forward time jump, crossing midnight if needed. False sets the time directly.

## Returns

No return value.

## Notes

Client only. The extra preparation step is optional in practice when explicitly passed as false.

## Example

```lua
SetClockTime(12, 30, 0, false)
```

See also: GetClockHours, GetSecondsSinceBaseYear
