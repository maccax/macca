---
name: PrepareSound
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PrepareSound

Moves the preparation of a created sound forward.

```lua
PrepareSound(soundId: integer): void
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.

## Returns

No return value.

## Notes

Client only. Opened with the menu sounds on 18/12/2026; PlaySound prepares the sound itself.

## Example

```lua
PrepareSound(sound)
```

See also: CreateSound, IsSoundPrepared
