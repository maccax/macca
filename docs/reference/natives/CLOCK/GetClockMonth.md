---
name: GetClockMonth
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetClockMonth

Reads the month from the in-game calendar.

```lua
GetClockMonth(): integer
```

## Returns

Month index from 0 (January) through 11 (December). Add 1 for display.

## Notes

Client only.

## Example

```lua
print(GetClockMonth() + 1)
```

See also: GetClockYear, GetClockDayOfWeek
