---
name: SetModularHudHasUniversalScoreTimers
kind: native
category: DATABINDING
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
SetModularHudHasUniversalScoreTimers(true)
```
