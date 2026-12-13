---
name: SetGameTimestampDayOfMonth
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# SetGameTimestampDayOfMonth

Replaces the day of the month in a 32-bit timestamp and writes it back. Days start at 1.

```lua
SetGameTimestampDayOfMonth(timestamp: output pointer, dayOfMonth: integer): void
```

## Parameters

- `timestamp` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `dayOfMonth` (integer): 32-bit integer. Its domain is unconfirmed. Observed: 1.

## Returns

No return value.

## Notes

A typed binding with caller-owned storage is required.
