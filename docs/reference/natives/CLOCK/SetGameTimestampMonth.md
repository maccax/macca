---
name: SetGameTimestampMonth
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# SetGameTimestampMonth

Replaces the month in a 32-bit timestamp and writes it back. January is 0 and December is 11.

```lua
SetGameTimestampMonth(timestamp: output pointer, month: integer): void
```

## Parameters

- `timestamp` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `month` (integer): 32-bit integer. Its domain is unconfirmed. Observed: 0.

## Returns

No return value.

## Notes

A typed binding with caller-owned storage is required.
