---
name: GetMonthFromTimestamp
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# GetMonthFromTimestamp

Returns the zero-based month of a nonnegative timestamp in seconds since 1 January 1970. January is 0 and December is 11.

```lua
GetMonthFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.

## Returns

Signed 32-bit integer. Returns the zero-based month of a nonnegative timestamp in seconds since 1 January 1970.

## Notes

Experimental client call.
