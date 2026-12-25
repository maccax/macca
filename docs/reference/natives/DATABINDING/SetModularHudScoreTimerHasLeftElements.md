---
name: SetModularHudScoreTimerHasLeftElements
kind: native
category: DATABINDING
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
SetModularHudScoreTimerHasLeftElements(true)
```
