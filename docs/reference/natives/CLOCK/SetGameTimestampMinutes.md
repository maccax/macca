---
name: SetGameTimestampMinutes
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# SetGameTimestampMinutes

Replaces the minute component of a caller-owned timestamp. Supply a minute from 0 to 59.

```lua
SetGameTimestampMinutes(timestamp: in/out pointer, minute: integer): void
```

## Parameters

- `timestamp` (in/out pointer): Whole seconds since 1 January 1970. Calendar component queries are established for nonnegative values. The observed memory access extends at least 4 bytes from the base.
- `minute` (integer): Replacement minute, from 0 through 59. Observed values (0).

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.
