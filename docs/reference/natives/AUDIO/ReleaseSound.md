---
name: ReleaseSound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ReleaseSound

Releases a created sound (and its hold on the sound set). Once per successful creation.

```lua
ReleaseSound(soundId: integer): void
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: once per sound created.

## Example

```lua
ReleaseSound(sound)
```

See also: CreateSound, ReleaseSoundSet
