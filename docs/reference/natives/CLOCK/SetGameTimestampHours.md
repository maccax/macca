---
name: SetGameTimestampHours
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# SetGameTimestampHours

Replaces the hour component of a caller-owned timestamp. Supply an hour from 0 to 23.

```lua
SetGameTimestampHours(timestamp: in/out pointer, hour: integer): void
```

## Parameters

- `timestamp` (in/out pointer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values. The observed memory access extends at least 4 bytes from the base.
- `hour` (integer): Replacement hour, from 0 through 23. Observed values (0, 12, 17, 8).

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.
