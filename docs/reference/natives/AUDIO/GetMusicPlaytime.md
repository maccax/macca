---
name: GetMusicPlaytime
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetMusicPlaytime

Returns music playback time in whole milliseconds, or -1 when unavailable.

```lua
GetMusicPlaytime(): integer
```

## Returns

Whole milliseconds, or -1 if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetMusicPlaytime())
```
