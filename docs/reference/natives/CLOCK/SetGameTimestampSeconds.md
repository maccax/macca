---
name: SetGameTimestampSeconds
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# SetGameTimestampSeconds

Replaces the seconds component of a packed timestamp in place. Use seconds 0 through 59.

```lua
SetGameTimestampSeconds(timestamp: integer, seconds: integer): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `seconds` (integer): Seconds from 0 to 59.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only.
