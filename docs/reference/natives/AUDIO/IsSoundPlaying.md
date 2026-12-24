---
name: IsSoundPlaying
kind: native
category: AUDIO
status: stable
confidence: verified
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

Client only. Tried in game on 24/12/2026: a sound is heard 76 to 107 ms after PlaySound, and lasts from 54 ms to 4 s.

## Example

```lua
PlaySound(sound)
Wait(200) -- it starts about a tenth of a second later
while IsSoundPlaying(sound) do Wait(0) end
```

See also: PlaySound, StopSound
