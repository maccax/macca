---
name: GetClockDayOfMonth
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetClockDayOfMonth

Returns the day of the month on the game calendar.

```lua
GetClockDayOfMonth(): integer
```

## Returns

The day of the month on the game calendar.

## Notes

Client only.

## Example

```lua
print(GetClockDayOfMonth(), GetClockMonth() + 1, GetClockYear())
```

See also: GetClockDayOfWeek, GetClockSeconds
