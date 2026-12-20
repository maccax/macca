---
name: PhotoModeThisFrame
kind: native
category: CAM
status: stable
confidence: strong
---

# PhotoModeThisFrame

Hides the game HUD for this frame. Repeat each frame to keep it hidden.

```lua
PhotoModeThisFrame(): void
```

## Returns

No return value.

## Notes

Called in game without error on 20/12/2026, but its effect was not seen there. Client only.

## Example

```lua
CreateThread(function()
    PhotoModeThisFrame()
    Wait(0)
end)
```

See also: IsGameplayCamRendering
