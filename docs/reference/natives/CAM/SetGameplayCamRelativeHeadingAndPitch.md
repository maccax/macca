---
name: SetGameplayCamRelativeHeadingAndPitch
kind: native
category: CAM
status: stable
confidence: strong
---

# SetGameplayCamRelativeHeadingAndPitch

Sets gameplay camera heading and pitch together with a shared adjustment.

```lua
SetGameplayCamRelativeHeadingAndPitch(heading: number, pitch: number, adjustment: number): void
```

## Parameters

- `heading` (number): Heading in degrees, wrapped around zero.
- `pitch` (number): Pitch, unit unconfirmed.
- `adjustment` (number): Shared adjustment for both axes, unit unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
SetGameplayCamRelativeHeadingAndPitch(45.0, -10.0, 1.0)
```
