---
name: SetCamRot
kind: native
category: CAM
status: stable
confidence: verified
---

# SetCamRot

Sets the Euler orientation of a script camera.

```lua
SetCamRot(cam: Cam, rotation: vector3, rotationOrder: integer = 2): void
```

## Parameters

- `cam` (Cam): Integer camera handle returned by CreateCamera.
- `rotation` (vector3): Euler angles in radians. The z component is heading at rotation order 2.
- `rotationOrder` (integer): Euler order index, 0 to 5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index remains unconfirmed. Default is 2.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function copyCameraRotation(cam)
    SetCamRot(cam, GetGameplayCamRot(2), 2)
end
```

See also: GetCamRot, GetGameplayCamRot
