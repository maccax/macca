---
name: HideHudAndRadarThisFrame
kind: function
category: HUD
status: stable
confidence: strong
---

# HideHudAndRadarThisFrame

Hides everything the game draws on the screen, for this frame.

```lua
HideHudAndRadarThisFrame(): void
```

## Returns

No return value.

## Notes

Client only. To call at every frame. Texts and pages of scripts stay. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
HideHudAndRadarThisFrame()
```

See also: HideHudComponentThisFrame, DisplayHud, DisplayRadar
