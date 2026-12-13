---
name: GetGameplayCamRot
kind: native
category: CAM
status: stable
confidence: verified
---

# GetGameplayCamRot

Returns the gameplay camera's Euler angles in radians.

```lua
GetGameplayCamRot(rotationOrder: integer = 2): vector3
```

## Parameters

- `rotationOrder` (integer): Euler order index, 0 to 5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index remains unconfirmed. Default is 2.

## Returns

The gameplay camera's Euler angles in radians.

## Notes

Client only.

## Example

```lua
print(GetGameplayCamRot())
```

See also: SetCamRot, GetCamRot, GetGameplayCamFov, GetGameplayCamRelativePitch
