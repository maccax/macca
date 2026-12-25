---
name: SetParticleFxLoopedEvolution
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# SetParticleFxLoopedEvolution

Sets a named evolution parameter on a looped particle effect.

```lua
SetParticleFxLoopedEvolution(effect: integer, evolutionHash: Hash, value: number): void
```

## Parameters

- `effect` (integer): Handle of a particle effect created by the script.
- `evolutionHash` (Hash): 32-bit name hash of a property defined by the particle effect.
- `value` (number): Value assigned to the named evolution channel. Often from 0.0 to 1.0.

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026: the flames of a body (fire_ped_core, fire_ped_hip and fire_ped_limb, in fire_core) do not show until 'strength' is set; at 1.0, they are full. An effect that stays invisible is often waiting for one of these properties.

## Example

```lua
-- Flames on the chest of a ped: without strength, nothing shows.
RequestNamedPtfxAsset('fire_core')
while not HasNamedPtfxAssetLoaded('fire_core') do Wait(0) end
UseParticleFxAsset('fire_core')
local chest = GetEntityBoneIndexByName(ped, 'SKEL_Spine3')
local flames = StartParticleFxLoopedOnEntityBoneWithOptions('fire_ped_core', ped, chest, vector3(0.0, 0.0, 0.0), vector3(0.0, 0.0, 0.0), 1.0, false, false, false)
SetParticleFxLoopedEvolution(flames, 'strength', 1.0)
```

See also: UseParticleFxAsset, DoesParticleFxLoopedExist, StopParticleFxLooped, RemoveParticleFx
