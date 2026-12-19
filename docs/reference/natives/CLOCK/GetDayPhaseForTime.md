---
name: GetDayPhaseForTime
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetDayPhaseForTime

Converts an hour, minute and second to a fraction of the day, then maps that fraction onto the game's day-phase curve. Valid components are 0-23, 0-59 and 0-59 respectively.

```lua
GetDayPhaseForTime(hours: integer, minutes: integer, seconds: integer): number
```

## Parameters

- `hours` (integer): Hour of the day, 0 through 23.
- `minutes` (integer): Minute within the hour, 0 through 59.
- `seconds` (integer): Second within the minute, 0 through 59.

## Returns

Single-precision number.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDayPhaseForTime(0, 0, 0))
```
