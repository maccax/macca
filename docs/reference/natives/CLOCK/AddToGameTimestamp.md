---
name: AddToGameTimestamp
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# AddToGameTimestamp

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Adds the time of day offset, then days, months and years to the supplied timestamp in place.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddToGameTimestamp(timestamp, secondsDelta, minutesDelta, hoursDelta, daysDelta, monthsDelta, yearsDelta)
```
