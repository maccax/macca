---
name: LoadSoundSet
kind: native
category: AUDIO
status: stable
confidence: strong
---

# LoadSoundSet

Moves the loading of a reserved sound set forward.

```lua
LoadSoundSet(soundSetId: integer): void
```

## Parameters

- `soundSetId` (integer): Index returned by RequestSoundSet.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: menu sounds of the game played by a resource.

## Example

```lua
-- A sound of the menus (MAP_MENU_SOUNDSET).
local set = RequestSoundSet('MAP_MENU_SOUNDSET', false)
if set < 0 then return end
LoadSoundSet(set)
while not HasSoundSetLoaded(set) do Wait(0) end
local sound = CreateSound(set, 'NAV_UP')
if sound >= 0 then PlaySound(sound) end
```

See also: RequestSoundSet, HasSoundSetLoaded
