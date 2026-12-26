---
name: AddToGameTimestamp
kind: native
category: CLOCK
status: stable
confidence: verified
---

# AddToGameTimestamp

Adds the time of day offset, then days, months and years to the supplied timestamp in place.

```lua
AddToGameTimestamp(timestamp: integer, secondsDelta: integer, minutesDelta: integer, hoursDelta: integer, daysDelta: integer, monthsDelta: integer, yearsDelta: integer): integer
```

## Parameters

- `timestamp` (integer): Address of a game timestamp to read and update in place.
- `secondsDelta` (integer): Seconds to add.
- `minutesDelta` (integer): Minutes to add.
- `hoursDelta` (integer): Hours to add.
- `daysDelta` (integer): Days to add after the hours.
- `monthsDelta` (integer): Months to add after the days.
- `yearsDelta` (integer): Years to add last.

## Returns

The timestamp after adding the time offset, then days, months and years.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AddToGameTimestamp(0, 0, 0, 0, 0, 0, 0))
```
