---
name: DoesSoundSetHaveSound
kind: native
category: AUDIO
status: stable
confidence: verified
---

# DoesSoundSetHaveSound

Tells whether a sound set holds a sound name.

```lua
DoesSoundSetHaveSound(soundSetId: integer, soundNameHash: Hash): boolean
```

## Parameters

- `soundSetId` (integer): Index returned by RequestSoundSet.
- `soundNameHash` (Hash): Hash of a sound name, in lower case.

## Returns

True if the set holds this sound.

## Notes

Client only. Load the set first. The only one that proves a set or a sound exists: the other functions say yes to invented names. Tried in game on 24/12/2026 on 54,751 sounds of 11,638 sets: always right. A few sounds are there but empty, and never play (SET_DESTINATION in MAP_MENU_SOUNDSET).

## Example

```lua
if DoesSoundSetHaveSound(set, 'NAV_UP') then --[[ NAV_UP is in the set ]] end
```

See also: RequestSoundSet, CreateSound
