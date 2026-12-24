---
name: ReleaseSoundSet
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ReleaseSoundSet

Releases a reserved sound set. Once per successful reservation.

```lua
ReleaseSoundSet(soundSetId: integer): void
```

## Parameters

- `soundSetId` (integer): Index returned by RequestSoundSet.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: once per set reserved.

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

See also: RequestSoundSet, ReleaseSound
