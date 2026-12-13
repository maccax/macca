---
name: GetSecondsFromTimestamp
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# GetSecondsFromTimestamp

Returns the seconds component, 0 through 59, of a nonnegative timestamp counted in seconds from 1 January 1970.

```lua
GetSecondsFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values.

## Returns

Signed 32-bit integer. Returns the seconds component, 0 through 59, of a nonnegative timestamp counted in seconds from 1 January 1970.

## Notes

Experimental client call.
