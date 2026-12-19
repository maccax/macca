---
name: RequestSoundSet
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RequestSoundSet

Reserves a sound set of the game for this script; a set already reserved is shared.

```lua
RequestSoundSet(soundSetHash: Hash, deferLoad: boolean): integer
```

## Parameters

- `soundSetHash` (Hash): Hash of a sound set of the game, in lower case (MAP_MENU_SOUNDSET: 0xB08A516C).
- `deferLoad` (boolean): false: start loading now.

## Returns

The sound set's index, 0 to 39, or -1.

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

See also: LoadSoundSet, HasSoundSetLoaded, CreateSound, ReleaseSoundSet
