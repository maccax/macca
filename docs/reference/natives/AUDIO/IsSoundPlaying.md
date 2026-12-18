---
name: IsSoundPlaying
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsSoundPlaying

Tells whether a sound is playing.

```lua
IsSoundPlaying(soundId: integer): boolean
```

## Parameters

- `soundId` (integer): Index returned by CreateSound.

## Returns

True while the sound plays. It may read false before it starts.

## Notes

Client only. Seen in game on 18/12/2026: menu sounds of the game played by a resource. Objects are passed as bytes (string.pack), header included.

## Example

```lua
while IsSoundPlaying(sound) do Wait(0) end
```

See also: PlaySound, StopSound
