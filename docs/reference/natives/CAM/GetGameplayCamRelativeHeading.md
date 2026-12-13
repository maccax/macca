---
name: GetGameplayCamRelativeHeading
kind: native
category: CAM
status: stable
confidence: strong
---

# GetGameplayCamRelativeHeading

Returns the gameplay camera’s relative horizontal angle.

```lua
GetGameplayCamRelativeHeading(): number
```

## Returns

The gameplay camera’s relative horizontal angle.

## Notes

Client only. The angular unit at this call boundary is unconfirmed.

## Example

```lua
print(GetGameplayCamRelativeHeading())
```

See also: GetGameplayCamRelativePitch, GetFinalRenderedCamFov
