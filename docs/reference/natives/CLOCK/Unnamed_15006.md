---
name: Unnamed_15006
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# Unnamed_15006

Converts an hour, minute and second to a fraction of the day, then maps that fraction onto the game's day-phase curve. Valid components are 0 to 23, 0 to 59 and 0 to 59 respectively.

```lua
Unnamed_15006(hours: integer, minutes: integer, seconds: integer): number
```

## Parameters

- `hours` (integer): Hour of the day, 0 through 23.
- `minutes` (integer): Minute within the hour, 0 through 59.
- `seconds` (integer): Second within the minute, 0 through 59.

## Returns

Single-precision number.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15006` is a placeholder. An idea? Open an issue.
