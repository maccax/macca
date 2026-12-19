---
name: HasSoundSetLoaded
kind: native
category: AUDIO
status: stable
confidence: strong
---

# HasSoundSetLoaded

Tells whether a reserved sound set is loaded.

```lua
HasSoundSetLoaded(soundSetId: integer): boolean
```

## Parameters

- `soundSetId` (integer): Index returned by RequestSoundSet.

## Returns

True once the sound set is loaded.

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

See also: RequestSoundSet, LoadSoundSet
