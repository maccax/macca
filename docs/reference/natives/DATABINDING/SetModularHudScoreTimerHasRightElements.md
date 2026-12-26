---
name: SetModularHudScoreTimerHasRightElements
kind: native
category: DATABINDING
status: experimental
confidence: verified
---

# SetModularHudScoreTimerHasRightElements

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Indicates whether the right side of the score and timer panel has any items.

```lua
SetModularHudScoreTimerHasRightElements(hasElements: boolean): void
```

## Parameters

- `hasElements` (boolean): True when this side has at least one item, false when empty.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetModularHudScoreTimerHasRightElements(true)
```
