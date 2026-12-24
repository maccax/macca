---
name: ShakeCam
kind: native
category: CAM
status: stable
confidence: strong
---

# ShakeCam

Shakes a camera made by a script.

```lua
ShakeCam(camera: Cam, shakeHash: Hash, amplitude: number): void
```

## Parameters

- `camera` (Cam): A camera made by a script.
- `shakeHash` (Hash): The shake: [camera-shakes.md](../../camera-shakes.md) has the list, for example "HAND_SHAKE".
- `amplitude` (number): How strong: 1.0 for the shake as it is made, less to soften it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the camera moves like one held by hand
local function heldByHand(cam)
    ShakeCam(cam, 'HAND_SHAKE', 0.5)
end
```

See also: StopGameplayCamShaking, ShakeGameplayCam, IsCamShaking, IsGameplayCamShaking
