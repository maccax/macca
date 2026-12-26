---
name: SetModularHudScoreTimerHasLeftElements
kind: native
category: DATABINDING
status: stable
confidence: verified
---

# SetModularHudScoreTimerHasLeftElements

Indicates whether the left side of the score and timer panel has any items.

```lua
SetModularHudScoreTimerHasLeftElements(hasElements: boolean): void
```

## Parameters

- `hasElements` (boolean): True when this side has at least one item, false when empty.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudScoreTimerHasLeftElements(true)
```
