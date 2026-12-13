---
name: GetMillisecondsPerGameMinute
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetMillisecondsPerGameMinute

Returns the number of real milliseconds per in-game minute.

```lua
GetMillisecondsPerGameMinute(): integer
```

## Returns

The number of real milliseconds per in-game minute.

## Notes

Client only.

## Example

```lua
print(GetMillisecondsPerGameMinute())
```

See also: GetSecondsSinceBaseYear, GetClockYear
