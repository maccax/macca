---
name: GetSecondsSinceBaseYear
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetSecondsSinceBaseYear

Converts the in-game calendar date and time to an elapsed-second count.

```lua
GetSecondsSinceBaseYear(): integer
```

## Returns

Signed number of in-game seconds relative to the base year 1970.

## Notes

Client only. Use GetUnixTimeSeconds for the real-world Unix clock.

## Example

```lua
print(GetSecondsSinceBaseYear())
```

See also: GetUnixTimeSeconds, GetClockYear, GetClockHours
