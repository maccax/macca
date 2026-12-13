---
name: GetGameplayCamCoord
kind: native
category: CAM
status: stable
confidence: verified
---

# GetGameplayCamCoord

Returns the world position of the gameplay camera.

```lua
GetGameplayCamCoord(): vector3
```

## Returns

The world position of the gameplay camera.

## Notes

Client only.

## Example

```lua
print(GetGameplayCamCoord())
```

See also: SetCamCoord, GetFinalRenderedCamCoord
