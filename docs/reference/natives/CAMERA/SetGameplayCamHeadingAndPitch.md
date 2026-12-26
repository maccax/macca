---
name: SetGameplayCamHeadingAndPitch
kind: native
category: CAMERA
status: stable
confidence: strong
---

# SetGameplayCamHeadingAndPitch

Sets gameplay camera heading and pitch. An option triggers an extra update.

```lua
SetGameplayCamHeadingAndPitch(heading: number, pitch: number, adjustment: number, option: boolean): void
```

## Parameters

- `heading` (number): World heading in degrees.
- `pitch` (number): Vertical pitch in degrees, negative to look down.
- `adjustment` (number): Adjustment shared by both axes, zero observed.
- `option` (boolean): Requests an extra update, exact effect unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- where the player faces, looking a little down
SetGameplayCamHeadingAndPitch(GetEntityHeading(PlayerPedId()), -12.0, 0.0, true)
```
