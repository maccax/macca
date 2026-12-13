---
name: SubtractFromGameTimestamp
kind: native
category: CLOCK
status: experimental
confidence: guess
---

# SubtractFromGameTimestamp

Subtracts signed calendar and time components from a packed timestamp and writes the revised timestamp back.

```lua
SubtractFromGameTimestamp(timestamp: input/output buffer, seconds: integer, minutes: integer, hours: integer, days: integer, months: integer, years: integer): void
```

## Parameters

- `timestamp` (input/output buffer): Four-byte packed timestamp, read and replaced in the same buffer.
- `seconds` (integer): Signed number of seconds to subtract. Observed values (0).
- `minutes` (integer): Signed number of minutes to subtract. Observed values (0).
- `hours` (integer): Signed number of hours to subtract. Observed values (0, 1).
- `days` (integer): Signed number of days to subtract. Observed values (0).
- `months` (integer): Signed number of calendar months to subtract. Observed values (0).
- `years` (integer): Signed number of calendar years to subtract. Observed values (0).

## Returns

No return value.

## Notes

Wait for a verified binding before invoking it.
