---
name: SetModularHudTargetTrophyRank
kind: native
category: HUD
status: experimental
confidence: verified
---

# SetModularHudTargetTrophyRank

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
