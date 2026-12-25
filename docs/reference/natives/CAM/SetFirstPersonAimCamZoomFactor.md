---
name: SetFirstPersonAimCamZoomFactor
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetFirstPersonAimCamZoomFactor

Sets the first-person aiming camera zoom factor between 0 and 1.

```lua
SetFirstPersonAimCamZoomFactor(zoomFactor: number): void
```

## Parameters

- `zoomFactor` (number): Normalized zoom factor from 0 to 1.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetFirstPersonAimCamZoomFactor(1.0)
```
