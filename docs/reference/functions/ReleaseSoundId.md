---
name: ReleaseSoundId
kind: function
category: AUDIO
status: stable
confidence: verified
---

# ReleaseSoundId

Stops the sound and gives its number back.

```lua
ReleaseSoundId(soundId: integer): void
```

## Parameters

- `soundId` (integer): A number from GetSoundId.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
ReleaseSoundId(id)
```

See also: GetSoundId
