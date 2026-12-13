---
name: GetDayOfMonthFromTimestamp
kind: native
category: CLOCK
status: experimental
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

Experimental client call.

See also: GetClockSeconds, GetClockMinutes
