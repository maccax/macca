---
name: IsGameplayCamRendering
kind: native
category: CAM
status: stable
confidence: strong
---

# IsGameplayCamRendering

Checks whether the gameplay camera is rendering the view.

```lua
IsGameplayCamRendering(): boolean
```

## Returns

true if the gameplay camera is rendering the view, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsGameplayCamRendering())
```

See also: ClearGameplayCamScriptState, SetGameplayCamBaseViewMode, PhotoModeThisFrame, IsCamRendering, IsCinematicCamRendering
