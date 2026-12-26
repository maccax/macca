---
name: CreateSound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# CreateSound

Creates a sound from a loaded sound set.

```lua
CreateSound(soundSetId: integer, soundNameHash: Hash, creation: table = nil): integer
```

## Parameters

- `soundSetId` (integer): Index returned by RequestSoundSet.
- `soundNameHash` (Hash): The sound's name in the set, or its hash.
- `creation` (table): Optional. Its fields are below. Bytes made with string.pack still work.

### The fields of `creation`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `entity` | entity |  | An entity the sound belongs to. |
| `policy` | integer | 2 | 0 reuses a sound already made, 1 replaces it, 2 takes a new one. |

## Returns

The sound's index, 0 to 99, or -1. A name the set does not have gives an index too: DoesSoundSetHaveSound tells.

## Notes

Client only. Seen in game on 18/12/2026: menu sounds of the game played by a resource. Macca releases what you got from it when your resource stops.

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

See also: RequestSoundSet, PlaySound, ReleaseSound
