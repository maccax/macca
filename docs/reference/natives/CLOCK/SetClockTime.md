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

- `hours` (integer): Hour on the game clock, 0 to 23.
- `minutes` (integer): Minute within the hour, 0 to 59.
- `seconds` (integer): Second within the minute, 0 to 59.
- `prepare` (boolean): true performs an extra clock preparation step, false sets the time directly. Its visible effect is unknown.

## Returns

No return value.

## Notes

Client only. The extra preparation step is optional in practice when explicitly passed as false.

## Example

```lua
SetClockTime(12, 30, 0, false)
```

See also: GetClockHours, GetSecondsSinceBaseYear
