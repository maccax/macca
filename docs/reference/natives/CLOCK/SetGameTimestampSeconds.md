---
name: SetGameTimestampSeconds
kind: native
category: CLOCK
status: experimental
confidence: guess
---

# SetGameTimestampSeconds

Replaces the seconds component of a packed timestamp in place. Use seconds 0 through 59.

```lua
SetGameTimestampSeconds(timestamp: input/output buffer, seconds: integer): void
```

## Parameters

- `timestamp` (input/output buffer): Four-byte packed timestamp, read and replaced in the same buffer.
- `seconds` (integer): Replacement seconds field of the packed timestamp, 0 through 59. Observed values (0).

## Returns

No return value.

## Notes

Wait for a verified binding before invoking it.
