---
name: DisplayHud
kind: function
category: HUD
status: stable
confidence: strong
---

# DisplayHud

Shows or hides what the game draws on the screen, except the minimap.

```lua
DisplayHud(shown: boolean): void
```

## Parameters

- `shown` (boolean): false: hidden until true.

## Returns

No return value.

## Notes

Client only. Given back when the resource stops. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
DisplayHud(false)
DisplayRadar(false)
```

See also: DisplayRadar, HideHudAndRadarThisFrame
