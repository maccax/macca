---
name: GetFinalRenderedCamFov
kind: native
category: CAM
status: stable
confidence: strong
---

# GetFinalRenderedCamFov

Returns the field of view of the final rendered camera.

```lua
GetFinalRenderedCamFov(): number
```

## Returns

The field of view of the final rendered camera.

## Notes

Client only. The angular unit at this call boundary is not confirmed yet.

## Example

```lua
print(GetFinalRenderedCamFov())
```

See also: GetGameplayCamRelativeHeading, GetGameplayCamFov
