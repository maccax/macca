---
name: SubtractFromGameTimestamp
kind: native
category: CLOCK
status: stable
confidence: verified
---

# SubtractFromGameTimestamp

Subtracts signed calendar and time components from a packed timestamp and writes the revised timestamp back.

```lua
SubtractFromGameTimestamp(timestamp: integer, seconds: integer, minutes: integer, hours: integer, days: integer, months: integer, years: integer): integer
```

## Parameters

- `timestamp` (integer): Packed timestamp in seconds since 1970.
- `seconds` (integer): Seconds to subtract.
- `minutes` (integer): Minutes to subtract.
- `hours` (integer): Hours to subtract.
- `days` (integer): Days to subtract.
- `months` (integer): Months to subtract.
- `years` (integer): Years to subtract.

## Returns

- `timestamp` (integer): Updated timestamp.

## Notes

Client only. Checked in game on 19/12/2026: one hour taken off the returned date.

## Example

```lua
local timestamp = SubtractFromGameTimestamp(0, 0, 0, 0, 0, 0, 0)
print(timestamp)
```
