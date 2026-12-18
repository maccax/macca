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
ReleaseSoundSet(set)
```

See also: RequestSoundSet, ReleaseSound
