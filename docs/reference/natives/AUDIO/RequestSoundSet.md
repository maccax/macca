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

The sound set's index, 0 to 39, or -1. A name the game does not have gives an index too: DoesSoundSetHaveSound tells.

## Notes

Client only. Seen in game on 18/12/2026: menu sounds of the game played by a resource. Macca releases what you got from it when your resource stops.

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

See also: LoadSoundSet, HasSoundSetLoaded, CreateSound, ReleaseSoundSet
