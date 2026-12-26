---
name: GetCamFarClip
kind: native
category: CAM
status: stable
confidence: verified
---

# GetCamFarClip

Reads the camera far clipping distance or returns zero for a missing camera.

```lua
GetCamFarClip(camera: integer): number
```

## Parameters

- `camera` (integer): Script camera ID.

## Returns

The camera's far clipping distance, or 0 if the camera is missing.

## Notes

Client only. Checked in game on 21/12/2026: 800 for a new scripted camera.

## Example

```lua
print(GetCamFarClip(0))
```
