---
name: SetModularHudTargetTrophyRank
kind: native
category: HUD
status: experimental
confidence: verified
---

# SetModularHudTargetTrophyRank

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the timer target trophy rank. Zero hides it.

```lua
SetModularHudTargetTrophyRank(rank: integer): void
```

## Parameters

- `rank` (integer): Trophy rank or zero to hide it.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetModularHudTargetTrophyRank(rank)
```
