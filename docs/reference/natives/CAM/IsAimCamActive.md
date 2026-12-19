---
name: IsAimCamActive
kind: native
category: CAM
status: stable
confidence: strong
---

# IsAimCamActive

Checks whether the aiming camera is active.

```lua
IsAimCamActive(): boolean
```

## Returns

True if the aiming camera is active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAimCamActive())
```

See also: ReactivatePedHeadshotExecuteSlowcam, IsFirstPersonAimCamActive, GetFinalRenderedCamCoord, GetFinalRenderedCamRot
