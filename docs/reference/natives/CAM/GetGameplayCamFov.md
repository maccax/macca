---
name: GetGameplayCamFov
kind: native
category: CAM
status: stable
confidence: strong
---

# GetGameplayCamFov

Returns the gameplay camera's field of view.

```lua
GetGameplayCamFov(): number
```

## Returns

The gameplay camera's field of view.

## Notes

Client only. The angular unit at this call boundary is not confirmed yet.

## Example

```lua
print(GetGameplayCamFov())
```

See also: GetFinalRenderedCamFov, GetGameplayCamRot
