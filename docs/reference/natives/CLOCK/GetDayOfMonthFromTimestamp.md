---
name: GetDayOfMonthFromTimestamp
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetDayOfMonthFromTimestamp

Returns the day of the month, 1 through 31, from a nonnegative timestamp in seconds since 1 January 1970.

```lua
GetDayOfMonthFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.

## Returns

Signed 32-bit integer. Returns the day of the month, 1 through 31, from a nonnegative timestamp in seconds since 1 January 1970.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDayOfMonthFromTimestamp(0))
```

See also: GetClockSeconds, GetClockMinutes
