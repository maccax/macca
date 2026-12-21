---
name: IsMusicPlaying
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsMusicPlaying

Checks whether the music manager reports active playback.

```lua
IsMusicPlaying(): boolean
```

## Returns

Checks whether the music manager reports active playback.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMusicPlaying())
```
