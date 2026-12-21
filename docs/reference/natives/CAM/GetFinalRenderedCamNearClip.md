---
name: GetFinalRenderedCamNearClip
kind: native
category: CAM
status: stable
confidence: strong
---

# GetFinalRenderedCamNearClip

Returns the near clipping distance of the final rendered view.

```lua
GetFinalRenderedCamNearClip(): number
```

## Returns

Returns the near clipping distance of the final rendered view.

## Notes

Client only. Checked in game on 21/12/2026: 0.15 in play.

## Example

```lua
print(GetFinalRenderedCamNearClip())
```
