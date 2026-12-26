---
name: PrepareSound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PrepareSound

Moves the preparation of a created sound forward.

```lua
PrepareSound(soundId: integer): void
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.

## Returns

No return value.

## Notes

Client only. It can be called since 18/12/2026, with the menu sounds; PlaySound prepares the sound itself.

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

See also: CreateSound, IsSoundPrepared
