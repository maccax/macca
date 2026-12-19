---
name: AudioIsMusicPlaying
kind: native
category: AUDIO
status: stable
confidence: strong
---

# AudioIsMusicPlaying

Reports whether music is currently playing.

```lua
AudioIsMusicPlaying(): boolean
```

## Returns

True if music is currently playing, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AudioIsMusicPlaying())
```
