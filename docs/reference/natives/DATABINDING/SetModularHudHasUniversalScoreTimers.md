---
name: SetModularHudHasUniversalScoreTimers
kind: native
category: DATABINDING
status: stable
confidence: verified
---

# SetModularHudHasUniversalScoreTimers

Tells the modular HUD whether universal score timers are present.

```lua
SetModularHudHasUniversalScoreTimers(present: boolean): void
```

## Parameters

- `present` (boolean): True when universal timers are present.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudHasUniversalScoreTimers(true)
```
