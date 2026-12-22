---
name: PlaySound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PlaySound

Asks for a created sound to play; it plays once it is prepared.

```lua
PlaySound(soundId: integer, playback: table = nil): void
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.
- `playback` (table): Optional: without it, the sound has no place, like those of the menus. Its fields are below. Bytes made with string.pack still work.

### The fields of `playback`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `entity` | entity |  | Plays it from this entity, and follows it. |
| `position` | vector3 |  | Plays it from this place. |
| `policy` | integer | 2 | As in CreateSound. |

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
-- From a place: PlaySound(sound, { position = vector3(-2037.0, -5686.0, 3.0) }). From an entity, that it follows: PlaySound(sound, { entity = vehicle }).
-- When it is no longer needed: ReleaseSound(sound), then ReleaseSoundSet(set).
```

See also: CreateSound, IsSoundPlaying, StopSound
