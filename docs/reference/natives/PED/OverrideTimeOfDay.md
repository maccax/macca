---
name: OverrideTimeOfDay
kind: native
category: PED
status: stable
confidence: strong
---

# OverrideTimeOfDay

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
OverrideTimeOfDay(0, 0, 0)
```
