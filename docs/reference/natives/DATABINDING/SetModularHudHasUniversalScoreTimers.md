---
name: SetModularHudHasUniversalScoreTimers
kind: native
category: DATABINDING
status: experimental
confidence: verified
---

# SetModularHudHasUniversalScoreTimers

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
