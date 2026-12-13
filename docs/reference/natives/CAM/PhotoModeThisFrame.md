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

Not available in game yet: the scripting layer still refuses this per-frame call. Client only.

## Example

```lua
CreateThread(function()
    PhotoModeThisFrame()
    Wait(0)
end)
```

See also: IsGameplayCamRendering
