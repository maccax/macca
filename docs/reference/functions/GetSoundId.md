---
name: GetSoundId
kind: function
category: AUDIO
status: stable
confidence: verified
---

# GetSoundId

Keeps a number to follow a sound.

```lua
GetSoundId(): integer
```

## Returns

A number for PlaySoundFrontend.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local id = GetSoundId()
PlaySoundFrontend(id, 'SELECT')
Wait(500)
while not HasSoundFinished(id) do Wait(0) end
ReleaseSoundId(id)
```

See also: HasSoundFinished, ReleaseSoundId
