---
name: DoesSoundSetHaveSound
kind: native
category: AUDIO
status: stable
confidence: strong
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

Client only. Opened with the menu sounds on 18/12/2026; not tried on its own.

## Example

```lua
if DoesSoundSetHaveSound(set, 0xDCC558BB) then --[[ NAV_UP is in the set ]] end
```

See also: RequestSoundSet, CreateSound
