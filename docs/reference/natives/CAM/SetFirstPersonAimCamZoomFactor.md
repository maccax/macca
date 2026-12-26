---
name: SetFirstPersonAimCamZoomFactor
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetFirstPersonAimCamZoomFactor(1.0)
```
