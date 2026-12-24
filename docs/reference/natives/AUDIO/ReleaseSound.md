---
name: ReleaseSound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ReleaseSound

Releases a created sound (and its hold on the sound set). Once per successful creation.

```lua
ReleaseSound(soundId: integer): void
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: once per sound created.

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

See also: CreateSound, ReleaseSoundSet
