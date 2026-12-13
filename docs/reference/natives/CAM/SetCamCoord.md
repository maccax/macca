---
name: SetCamCoord
kind: native
category: CAM
status: stable
confidence: verified
---

# SetCamCoord

Moves a script camera to world coordinates.

```lua
SetCamCoord(cam: Cam, position: vector3): void
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.
- `position` (vector3): World position in x, y and z, in world distance units.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function copyCameraPosition(cam)
    SetCamCoord(cam, GetGameplayCamCoord())
end
```

See also: GetCamCoord, GetGameplayCamCoord
