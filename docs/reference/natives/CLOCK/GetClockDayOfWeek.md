---
name: GetClockDayOfWeek
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetClockDayOfWeek

Returns the weekday index on the game calendar.

```lua
GetClockDayOfWeek(): integer
```

## Returns

The weekday index on the game calendar.

## Notes

Client only. The correspondence between indices and weekday names is not confirmed yet.

## Example

```lua
print(GetClockDayOfWeek())
```

See also: GetClockMonth, GetClockDayOfMonth
