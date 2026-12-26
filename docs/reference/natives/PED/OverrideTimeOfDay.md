---
name: OverrideTimeOfDay
kind: native
category: PED
status: experimental
confidence: strong
---

# OverrideTimeOfDay

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Overrides the time used by some time-of-day calculations.

```lua
OverrideTimeOfDay(hours: integer, minutes: integer, seconds: integer): void
```

## Parameters

- `hours` (integer): Hour from 0 through 23.
- `minutes` (integer): Minutes from 0 through 59.
- `seconds` (integer): Seconds from 0 through 59.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
OverrideTimeOfDay(hours, minutes, seconds)
```
