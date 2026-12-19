---
name: IsGameplayCamLookingBehind
kind: native
category: CAM
status: stable
confidence: strong
---

# IsGameplayCamLookingBehind

Checks whether the gameplay camera is looking behind the player.

```lua
IsGameplayCamLookingBehind(): boolean
```

## Returns

True if the gameplay camera is looking behind the player.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsGameplayCamLookingBehind())
```

See also: GetFinalRenderedCamCoord, GetFinalRenderedCamRot, IsCinematicCamRendering, IsFirstPersonAimCamActive
