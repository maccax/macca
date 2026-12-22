---
name: GetGameplayCamRelativeHeading
kind: native
category: CAM
status: stable
confidence: strong
---

# GetGameplayCamRelativeHeading

Returns the gameplay camera's relative horizontal angle.

```lua
GetGameplayCamRelativeHeading(): number
```

## Returns

The gameplay camera's relative horizontal angle.

## Notes

Client only. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(GetGameplayCamRelativeHeading())
```

See also: GetGameplayCamRelativePitch, GetFinalRenderedCamFov
