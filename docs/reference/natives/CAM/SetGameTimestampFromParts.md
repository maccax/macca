---
name: SetGameTimestampFromParts
kind: native
category: CAM
status: experimental
confidence: verified
---

# SetGameTimestampFromParts

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Writes a game timestamp from six date and time components.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetGameTimestampFromParts(seconds, minutes, hours, dayOfMonth, month, year)
```
