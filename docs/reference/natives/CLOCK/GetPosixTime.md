---
name: GetPosixTime
kind: native
category: CLOCK
status: experimental
confidence: guess
---

# GetPosixTime

Writes six calendar and time components from the system clock. The time zone is unconfirmed.

```lua
GetPosixTime(year: out integer, month: out integer, day: out integer, hour: out integer, minute: out integer, second: out integer): void
```

## Parameters

- `year` (out integer): Calendar year as a whole number.
- `month` (out integer): Month component of the calendar date.
- `day` (out integer): Day of the month.
- `hour` (out integer): Clock component in the unit indicated by its name.
- `minute` (out integer): Clock component in the unit indicated by its name.
- `second` (out integer): Clock component in the unit indicated by its name.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
