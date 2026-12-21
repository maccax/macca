---
name: AnimpostfxSetWorldPosition
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxSetWorldPosition

Places an animated screen effect in the world, for the effects that spread from a point.

```lua
AnimpostfxSetWorldPosition(stackHash: Hash, position: vector3, scale: number = 1.0, optionA: boolean = false, optionB: boolean = false, optionC: boolean = false, optionD: boolean = false): void
```

## Parameters

- `stackHash` (Hash): The effect, as AnimpostfxGetStackhash gives it from a tag.
- `position` (vector3): Its place in the world.
- `scale` (number): 1.0 is what the game uses; what it changes is not known yet.
- `optionA` (boolean): Effect not known yet.
- `optionB` (boolean): Effect not known yet.
- `optionC` (boolean): Effect not known yet.
- `optionD` (boolean): Effect not known yet.

## Returns

No return value.

## Notes

Client only. Call it after AnimpostfxPlayTag. Read in the game, not tried on its own yet.

## Example

```lua
AnimpostfxPlayTag('Game_MeditationDistractionBase')
local stack = AnimpostfxGetStackhash('Game_MeditationDistractionBase')
AnimpostfxSetWorldPosition(stack, GetEntityCoords(PlayerPedId()))
```

See also: AnimpostfxPlayTag, AnimpostfxGetStackhash, AnimpostfxSetStrength
