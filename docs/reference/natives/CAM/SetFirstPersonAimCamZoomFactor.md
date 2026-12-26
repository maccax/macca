---
name: SetFirstPersonAimCamZoomFactor
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetFirstPersonAimCamZoomFactor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
