---
name: IsSoundPlaying
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsSoundPlaying

Tells whether a sound is playing.

```lua
IsSoundPlaying(soundId: integer): boolean
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.

## Returns

True while the sound plays. It may read false before it starts.

## Notes

Client only. Tried in game on 24/12/2026: a sound is heard 76 to 107 ms after PlaySound, and lasts from 54 ms to 4 s.

## Example

```lua
-- the sounds of the menus
CreateThread(function()
    local set = RequestSoundSet('MAP_MENU_SOUNDSET', false)
    if set < 0 then return end
    LoadSoundSet(set)
    while not HasSoundSetLoaded(set) do Wait(0) end
    local sound = CreateSound(set, 'NAV_UP')
    if sound >= 0 then
        PrepareSound(sound)
        while not IsSoundPrepared(sound) do Wait(0) end
        PlaySound(sound)
        Wait(200) -- it starts about a tenth of a second later
        while IsSoundPlaying(sound) do Wait(0) end
        ReleaseSound(sound)
    end
    ReleaseSoundSet(set)
end)
```

See also: PlaySound, StopSound
