---
name: GetClockYear
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetClockYear

Returns the year on the game calendar.

```lua
GetClockYear(): integer
```

## Returns

The year on the game calendar.

## Notes

Client only.

## Example

```lua
print(GetClockYear())
```

See also: GetMillisecondsPerGameMinute, GetClockMonth
