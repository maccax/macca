---
name: StopParticleFxLooped
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# StopParticleFxLooped

Stops an effect that lasts.

```lua
StopParticleFxLooped(effect: integer): void
```

## Parameters

- `effect` (integer): Number of the effect, as StartParticleFxLoopedAtCoord returns it.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026. The smoke already in the air fades by itself.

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

See also: RequestNamedPtfxAsset, HasNamedPtfxAssetLoaded, UseParticleFxAsset, StartParticleFxLoopedAtCoord, SetParticleFxLoopedColour
