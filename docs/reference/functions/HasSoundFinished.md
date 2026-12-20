---
name: HasSoundFinished
kind: function
category: AUDIO
status: stable
confidence: verified
---

# HasSoundFinished

Tells whether a sound is over.

```lua
HasSoundFinished(soundId: integer): boolean
```

## Parameters

- `soundId` (integer): A number from GetSoundId.

## Returns

true when nothing plays on it.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(HasSoundFinished(id))
```

See also: GetSoundId
