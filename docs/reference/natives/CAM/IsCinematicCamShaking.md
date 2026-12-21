---
name: IsCinematicCamShaking
kind: native
category: CAM
status: stable
confidence: verified
---

# IsCinematicCamShaking

Checks whether the cinematic camera is shaking.

```lua
IsCinematicCamShaking(): boolean
```

## Returns

Checks whether the cinematic camera is shaking.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsCinematicCamShaking())
```
