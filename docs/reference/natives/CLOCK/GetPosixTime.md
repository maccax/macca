---
name: GetPosixTime
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetPosixTime

Writes six calendar and time components from the system clock. They are in universal time (UTC).

```lua
GetPosixTime(): (integer, integer, integer, integer, integer, integer)
```

## Returns

- `year` (integer): System year.
- `month` (integer): System month.
- `day` (integer): Day of the month.
- `hour` (integer): Hour component.
- `minute` (integer): Minute component.
- `second` (integer): Second component.

## Notes

Client only. Checked in game on 19/12/2026: the real time, in universal time.

## Example

```lua
local year, month, day, hour, minute, second = GetPosixTime()
print(year, month, day, hour, minute, second)
```
