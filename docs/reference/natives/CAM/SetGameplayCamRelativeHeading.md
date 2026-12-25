---
name: SetGameplayCamRelativeHeading
kind: native
category: CAM
status: stable
confidence: verified
---

# SetGameplayCamRelativeHeading

Turns the camera of the game around the player.

```lua
SetGameplayCamRelativeHeading(heading: number, pitch: number = 0.0): void
```

## Parameters

- `heading` (number): Angle from the direction of the player or the vehicle, in degrees; 0.0 looks straight ahead.
- `pitch` (number, default 0.0): Tilt of the view, in degrees: 0.0 is level, above zero looks up, below zero looks down.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026, and measured on 25/12/2026: heading from -180 to 180 and the tilt are both exact. Until Macca 0.7.2, the second value was called part, went to the game in radians and was 1.0 by default: a call without it sent the view 57 degrees up, to the sky.

## Example

```lua
SetGameplayCamRelativeHeading(0.0) -- back behind the player
```

See also: SetGameplayCamRelativeHeadingAndPitch, GetGameplayCamRot, ResetGameplayCamPitch
