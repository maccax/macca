---
name: PlaySound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PlaySound

Asks for a created sound to play; it plays once it is prepared.

```lua
PlaySound(soundId: integer, playback: address(80)): void
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.
- `playback` (address(80)): The playback object, as bytes: +0x08 the source mode (uint32: 0 not attached, 1 an entity, 2 a position), +0x0C an optional entity reference (16 bytes), +0x28 a position (16 bytes), +0x44 the policy (uint32, 2 in the game's menus).

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: menu sounds of the game played by a resource. Objects are passed as bytes (string.pack), header included. Before the bridge fix of 18/12, an object aligned on 16 crashed the game.

## Example

```lua
-- NAV_UP from the map menu's sound set (MAP_MENU_SOUNDSET).
local set = RequestSoundSet('MAP_MENU_SOUNDSET', false)
if set < 0 then return end
LoadSoundSet(set)
while not HasSoundSetLoaded(set) do Wait(0) end
-- Creation: header, no entity, reuse policy 2 at +0x18.
local sound = CreateSound(set, 'NAV_UP', string.pack('<I8I8I8I4', 0, 0, 0, 2))
if sound >= 0 then
    -- Playback: mode 0 (not attached), policy 2 at +0x44.
    PlaySound(sound, string.rep('\0', 0x44) .. string.pack('<I4', 2))
end
-- When the menu closes: ReleaseSound(sound), then ReleaseSoundSet(set).
```

See also: CreateSound, IsSoundPlaying, StopSound
