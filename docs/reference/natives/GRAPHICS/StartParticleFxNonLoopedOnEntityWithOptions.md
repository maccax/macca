---
name: StartParticleFxNonLoopedOnEntityWithOptions
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# StartParticleFxNonLoopedOnEntityWithOptions

Plays an effect once on a character, a vehicle or an object: an impact, a burst of sparks, a splash.

```lua
StartParticleFxNonLoopedOnEntityWithOptions(effectHash: Hash, entity: Entity, offset: vector3, rotation: vector3, scale: number, axisX: boolean, axisY: boolean, axisZ: boolean, option: integer = 0): void
```

## Parameters

- `effectHash` (Hash): The effect, by its name or its hash. Select its file with UseParticleFxAsset before each call.
- `entity` (Entity): The character, vehicle or object that carries the effect.
- `offset` (vector3): How far from it, in metres.
- `rotation` (vector3): Angles around the three axes, in degrees.
- `scale` (number): Its size, 1.0 for the normal size.
- `axisX` (boolean): true flips the effect on X; what you see depends on the effect.
- `axisY` (boolean): true flips the effect on Y.
- `axisZ` (boolean): true flips the effect on Z.
- `option` (integer, 0 by default): Leave it at 0.

## Returns

No return value: an effect that plays once cannot be stopped or changed.

## Notes

Client only. Seen in game on 22/12/2026 with this effect; some effects of the game show nothing on their own, so look before you choose. Load the file and call UseParticleFxAsset before each call: the choice is cleared after it. An effect made to last does not start here: use StartParticleFxLoopedAtCoord or its sisters. Only this player sees it. A name the game does not have, or an effect that starts the other way (looped or not), is told once in the F8 console, with the line of the script.

## Example

```lua
local file, name = 'scr_generic', 'scr_generic_electric_sparks_switch'
RequestNamedPtfxAsset(file)
while not HasNamedPtfxAssetLoaded(file) do Wait(0) end
local ped = PlayerPedId()
UseParticleFxAsset(file)
StartParticleFxNonLoopedOnEntityWithOptions(name, ped, vector3(0.0, 0.0, 0.0), vector3(0.0, 0.0, 0.0), 1.0, false, false, false)
```

See also: RequestNamedPtfxAsset, HasNamedPtfxAssetLoaded, UseParticleFxAsset, StartParticleFxNonLoopedAtCoord, StartParticleFxNonLoopedOnEntityBoneWithOptions, StartParticleFxLoopedAtCoord
