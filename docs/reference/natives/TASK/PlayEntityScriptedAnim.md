---
name: PlayEntityScriptedAnim
kind: native
category: TASK
status: stable
confidence: verified
---

# PlayEntityScriptedAnim

Plays an animation clip on an entity, from an animation object. Load the dictionary first.

```lua
PlayEntityScriptedAnim(entity: Entity, anim: address(144)): void
```

## Parameters

- `entity` (Entity): The ped or entity to animate.
- `anim` (address(144)): The animation object, as bytes, its 8-byte header first: +0x08 the dictionary (uint32, full joaat), +0x0C the clip (uint32, full joaat), +0x10 the start phase (float, 0), +0x14 the rate (float, 1), +0x18 a weight (float, 1), +0x1C a bone filter (uint32, 0), +0x20 the blend-in (float, 0.125), +0x24 the blend-out (float, 0.125), +0x28 a time limit in ms (int32, -1 none), +0x2C 0, +0x30 0, +0x34 a mask (uint32, 0), +0x38 what it does at its end (uint64: 0 stops, 1 loops, 2 holds its last image), +0x40 its layer (uint64: 0 the whole body, 1 over the walk), +0x48 a mask (uint64, 0), +0x50 a float (-1); the rest 0.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: the gestures of the two main characters play; with the filter 0x35B1D869 at +0x1C and bit 0 of the mask at +0x40, only the upper body moves; blends of 0.5 and 0.6 are smoother than 0.125. Do not start it every frame. Right after leaving a vehicle, the game can cancel it on its first frame: check that GetEntityAnimCurrentTime moves, and ask again.

## Example

```lua
-- A nod of a main character, upper body only over walking or idling (filter 0x35B1D869, bit 0 of the mask at +0x40), softer blends.
local anim = string.pack('<I8I4I4fffI4ffi4I4I4I4I8I8I8f',
    0, 0x6CEC3DA5, GetHashKey('j_greet_nod_001'), 0, 1, 1, 0x35B1D869, 0.5, 0.6, -1, 0, 0, 0, 0, 1, 0, -1)
PlayEntityScriptedAnim(PlayerPedId(), anim)
```

See also: StopAnimTask, IsEntityPlayingAnim
