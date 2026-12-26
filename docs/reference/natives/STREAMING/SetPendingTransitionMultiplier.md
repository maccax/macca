---
name: SetPendingTransitionMultiplier
kind: native
category: STREAMING
status: experimental
confidence: probable
---

# SetPendingTransitionMultiplier

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the multiplier for the next transition processed. Its effect may persist during interpolation.

```lua
SetPendingTransitionMultiplier(multiplier: number): void
```

## Parameters

- `multiplier` (number): Scale factor, 0.5 observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPendingTransitionMultiplier(1.0)
```
