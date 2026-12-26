---
name: GetGameplayCamRot
kind: native
category: CAM
status: stable
confidence: verified
---

# GetGameplayCamRot

Returns the gameplay camera's Euler angles in degrees.

```lua
GetGameplayCamRot(rotationOrder: integer = 2): vector3
```

## Parameters

- `rotationOrder` (integer): Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.

## Returns

The gameplay camera's Euler angles in degrees.

## Notes

Client only. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(GetGameplayCamRot())
```

See also: SetCamRot, GetCamRot, GetGameplayCamFov, GetGameplayCamRelativePitch
