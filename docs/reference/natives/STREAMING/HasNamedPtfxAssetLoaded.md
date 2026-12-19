---
name: HasNamedPtfxAssetLoaded
kind: native
category: STREAMING
status: stable
confidence: strong
---

# HasNamedPtfxAssetLoaded

Tells whether a file of particle effects is loaded.

```lua
HasNamedPtfxAssetLoaded(assetHash: Hash): boolean
```

## Parameters

- `assetHash` (Hash): Name of the effect file, for example scr_act_race_st, or its key.

## Returns

true when the file is loaded, otherwise false.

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

See also: RequestNamedPtfxAsset, UseParticleFxAsset, StartParticleFxLoopedAtCoord, SetParticleFxLoopedColour, StopParticleFxLooped
