---
name: SetCamActiveWithInterp
kind: native
category: CAM
status: stable
confidence: strong
---

# SetCamActiveWithInterp

Activates the destination camera and interpolates from a second camera.

```lua
SetCamActiveWithInterp(toCamera: Cam, fromCamera: Cam, durationMs: integer, positionCurve: integer, rotationCurve: integer): void
```

## Parameters

- `toCamera` (Cam): Destination scripted camera, activated by this call.
- `fromCamera` (Cam): Source scripted camera, distinct from the destination.
- `durationMs` (integer): Duration in milliseconds. Seen in the game: 500, 2000, 8000.
- `positionCurve` (integer): Interpolation curve selector applied to the position channel. Accepted selectors are 0-41. Seen in the game: 4, 5, 21.
- `rotationCurve` (integer): Interpolation curve selector for orientation and related channels. Accepted selectors are 0-41. Seen in the game: 21.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- from one camera to the other, in two seconds
local function goTo(first, second)
    SetCamActiveWithInterp(second, first, 2000, 4, 21)
end
```

See also: CreateCameraWithParams, SetCamParams, DetachCam, DestroyCam
