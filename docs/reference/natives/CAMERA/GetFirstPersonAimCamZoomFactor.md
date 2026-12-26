---
name: GetFirstPersonAimCamZoomFactor
kind: native
category: CAMERA
status: stable
confidence: strong
---

# GetFirstPersonAimCamZoomFactor

Gets the zoom factor of the first-person aiming camera.

```lua
GetFirstPersonAimCamZoomFactor(): number
```

## Returns

The zoom factor of the first-person aiming camera.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetFirstPersonAimCamZoomFactor())
```
