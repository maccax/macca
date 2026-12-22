---
name: SetGameplayCamRelativeHeading
kind: native
category: CAM
status: stable
confidence: strong
---

# SetGameplayCamRelativeHeading

Turns the camera of the game around the player.

```lua
SetGameplayCamRelativeHeading(heading: number, part: number = 1.0): void
```

## Parameters

- `heading` (number): Angle from the direction of the player or the vehicle, in degrees; 0.0 looks straight ahead.
- `part` (number, default 1.0): Part of the turn that is applied, 1.0 for all of it.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026. As in the previous game, the angle is in degrees. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
SetGameplayCamRelativeHeading(0.0) -- back behind the player
```

See also: GetGameplayCamRot, StopRenderingScriptCamsUsingCatchUp
