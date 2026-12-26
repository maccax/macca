---
name: SetGameTimestampFromParts
kind: native
category: CAM
status: stable
confidence: verified
---

# SetGameTimestampFromParts

Writes a game timestamp from six date and time components.

```lua
SetGameTimestampFromParts(seconds: integer, minutes: integer, hours: integer, dayOfMonth: integer, month: integer, year: integer): integer
```

## Parameters

- `seconds` (integer): Seconds from 0 to 59.
- `minutes` (integer): Minutes from 0 to 59.
- `hours` (integer): Hours from 0 to 23.
- `dayOfMonth` (integer): One-based day valid for the month.
- `month` (integer): Month from 0 to 11.
- `year` (integer): Full year, checked from 1970 to 2499 before conversion.

## Returns

The game timestamp formed from the six date and time components.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetGameTimestampFromParts(0, 0, 0, 0, 0, 0))
```
