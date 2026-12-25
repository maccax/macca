---
name: ResetGameplayCamPitch
kind: native
category: CAM
status: stable
confidence: strong
---

# ResetGameplayCamPitch

Brings the tilt of the camera of the game back to its usual one.

```lua
ResetGameplayCamPitch(): void
```

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026: it straightens a camera left tilted up by StopRenderingScriptCamsUsingCatchUp.

## Example

```lua
ResetGameplayCamPitch()
```

See also: SetGameplayCamRelativeHeadingAndPitch, StopRenderingScriptCamsUsingCatchUp
