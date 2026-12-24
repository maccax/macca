---
name: HasSoundSetLoaded
kind: native
category: AUDIO
status: stable
confidence: strong
---

# HasSoundSetLoaded

Tells whether a reserved sound set is loaded. It does not prove that the set exists: DoesSoundSetHaveSound does.

```lua
HasSoundSetLoaded(soundSetId: integer): boolean
```

## Parameters

- `soundSetId` (integer): Index returned by RequestSoundSet.

## Returns

True once the sound set is loaded, and for a name the game does not have too.

## Notes

Client only. Tried in game on 24/12/2026 on 11,638 sets.

## Example

```lua
-- A sound of the menus.
local set = RequestSoundSet('MAP_MENU_SOUNDSET', false)
if set < 0 then return end
LoadSoundSet(set)
while not HasSoundSetLoaded(set) do Wait(0) end
local sound = CreateSound(set, 'NAV_UP')
if sound >= 0 then PlaySound(sound) end
-- When it is no longer needed: ReleaseSound(sound), then ReleaseSoundSet(set).
```

See also: RequestSoundSet, LoadSoundSet
