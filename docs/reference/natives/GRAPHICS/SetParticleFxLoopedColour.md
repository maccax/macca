---
name: SetParticleFxLoopedColour
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetParticleFxLoopedColour

Changes the colour of an effect that lasts.

```lua
SetParticleFxLoopedColour(effect: integer, redFactor: number, greenFactor: number, blueFactor: number): void
```

## Parameters

- `effect` (integer): Number of the effect, as StartParticleFxLoopedAtCoord returns it.
- `redFactor` (number): Red, from 0.0 to 1.0.
- `greenFactor` (number): Green, from 0.0 to 1.0.
- `blueFactor` (number): Blue, from 0.0 to 1.0.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026.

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

See also: RequestNamedPtfxAsset, HasNamedPtfxAssetLoaded, UseParticleFxAsset, StartParticleFxLoopedAtCoord, StopParticleFxLooped
