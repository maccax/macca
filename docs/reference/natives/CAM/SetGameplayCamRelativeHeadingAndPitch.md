---
name: SetGameplayCamRelativeHeadingAndPitch
kind: native
category: CAM
status: stable
confidence: strong
---

# SetGameplayCamRelativeHeadingAndPitch

Turns the camera of the game around the player and tilts it, both at once.

```lua
SetGameplayCamRelativeHeadingAndPitch(heading: number, pitch: number, adjustment: number): void
```

## Parameters

- `heading` (number): In degrees, from the way the player faces: 0.0 is right behind them.
- `pitch` (number): In degrees: below zero looks down, -3.0 almost straight ahead.
- `adjustment` (number): How it gets there: 1.0 goes at once. The other values are not tried.

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026: it straightens a camera left tilted up by StopRenderingScriptCamsUsingCatchUp. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- the camera right behind the player, looking slightly down
SetGameplayCamRelativeHeadingAndPitch(0.0, -3.0, 1.0)
```

See also: ResetGameplayCamPitch, StopRenderingScriptCamsUsingCatchUp
