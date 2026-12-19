---
name: CreateSound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# CreateSound

Creates a sound from a loaded sound set.

```lua
CreateSound(soundSetId: integer, soundNameHash: Hash, creation: address(32)): integer
```

## Parameters

- `soundSetId` (integer): Index returned by RequestSoundSet.
- `soundNameHash` (Hash): Hash of the sound's name in the set (NAV_UP: 0xDCC558BB).
- `creation` (address(32)): The creation object, as bytes (string.pack): +0x08 an optional entity reference (16 bytes), +0x18 the reuse policy (uint32: 0 reuses, 1 replaces, 2 takes a free entry), +0x1C and +0x1D two flags.

## Returns

The sound's index, 0 to 99, or -1.

## Notes

Client only. Seen in game on 18/12/2026: menu sounds of the game played by a resource. Objects are passed as bytes (string.pack), header included.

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

See also: RequestSoundSet, PlaySound, ReleaseSound
