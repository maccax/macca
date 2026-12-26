---
name: GetMinutesFromTimestamp
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# GetMinutesFromTimestamp

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Extracts the minute of the hour, from 0 through 59, from a nonnegative timestamp in seconds since 1 January 1970.

```lua
GetMinutesFromTimestamp(timestamp: integer): integer
```

## Parameters

- `timestamp` (integer): Nonnegative count of seconds since 1 January 1970.

## Returns

Minute of the hour, 0 through 59.

## Notes

Experimental client call.

See also: GetHoursFromTimestamp
