---
name: IsGameplayCamShaking
kind: native
category: CAM
status: stable
confidence: strong
---

# IsGameplayCamShaking

Checks whether the gameplay camera is shaking.

```lua
IsGameplayCamShaking(): boolean
```

## Returns

True if the gameplay camera is shaking.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsGameplayCamShaking())
```

See also: ShakeCam, StopGameplayCamShaking, ShakeGameplayCam, IsCamShaking
