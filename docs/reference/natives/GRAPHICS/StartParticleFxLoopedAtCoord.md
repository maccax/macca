---
name: StartParticleFxLoopedAtCoord
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# StartParticleFxLoopedAtCoord

Starts an effect that lasts at a place, until it is stopped.

```lua
StartParticleFxLoopedAtCoord(effectHash: Hash, position: vector3, rotation: vector3, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option: integer = 0): integer
```

## Parameters

- `effectHash` (Hash): Effect hash. Select its asset with UseParticleFxAsset before each call.
- `position` (vector3): Fixed world position with no entity attachment.
- `rotation` (vector3): Angles around the three axes, apparently in degrees.
- `scale` (number): Its size, 1.0 for the normal size, from 0 to 50.
- `axisX` (boolean): true flips the effect on X; what you see depends on the effect.
- `axisY` (boolean): true flips the effect on Y.
- `axisZ` (boolean): true flips the effect on Z.
- `option` (integer, 0 by default): Zero lets the game choose a variation seed. A nonzero integer appears to set the seed.

## Returns

Keep the handle to change or stop the effect. Zero means failure.

## Notes

Client only. Seen in game on 19/12/2026. Load the file and call UseParticleFxAsset first. Start it within about 200 metres of the player: asked for at 340 metres, it returns a handle but the effect never shows, even when the player comes closer. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A name the game does not have, or an effect that starts the other way (looped or not), is told once in the F8 console, with the line of the script.

## Example

```lua
local file, name = 'scr_act_race_st', 'scr_act_race_st_checkpoint_smoke'
RequestNamedPtfxAsset(file)
while not HasNamedPtfxAssetLoaded(file) do Wait(0) end
UseParticleFxAsset(file)
local smoke = StartParticleFxLoopedAtCoord(name, GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), 1.0, false, false, false)
SetParticleFxLoopedColour(smoke, 1.0, 0.2, 0.6)
Wait(5000)
StopParticleFxLooped(smoke)
```

See also: RequestNamedPtfxAsset, HasNamedPtfxAssetLoaded, UseParticleFxAsset, SetParticleFxLoopedColour, StopParticleFxLooped
