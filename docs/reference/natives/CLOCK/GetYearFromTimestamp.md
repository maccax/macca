---
name: GetYearFromTimestamp
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# GetYearFromTimestamp

Returns the calendar year of a nonnegative timestamp in seconds since 1 January 1970.

```lua
GetYearFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.

## Returns

Signed 32-bit integer. Returns the calendar year of a nonnegative timestamp in seconds since 1 January 1970.

## Notes

Experimental client call.
