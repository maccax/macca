---
name: ClearTimeOfDayOverride
kind: native
category: PED
status: stable
confidence: strong
---

# ClearTimeOfDayOverride

Clears the time override used by some time-of-day calculations.

```lua
ClearTimeOfDayOverride(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearTimeOfDayOverride()
```
