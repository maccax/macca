---
name: IsFirstPersonAimCamActive
kind: native
category: CAM
status: stable
confidence: verified
---

# IsFirstPersonAimCamActive

Checks whether the first-person aiming camera is active.

```lua
IsFirstPersonAimCamActive(): boolean
```

## Returns

True if the first-person aiming camera is active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsFirstPersonAimCamActive())
```

See also: ReactivatePedHeadshotExecuteSlowcam, IsAimCamActive, GetFinalRenderedCamCoord, GetFinalRenderedCamRot
