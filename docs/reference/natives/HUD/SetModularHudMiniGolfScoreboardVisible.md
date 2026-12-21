---
name: SetModularHudMiniGolfScoreboardVisible
kind: native
category: HUD
status: stable
confidence: verified
---

# SetModularHudMiniGolfScoreboardVisible

Shows or hides the minigolf scoreboard.

```lua
SetModularHudMiniGolfScoreboardVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): True to show, false to hide.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudMiniGolfScoreboardVisible(true)
```
