---
name: PlaySoundFromCoord
kind: function
category: AUDIO
status: stable
confidence: verified
---

# PlaySoundFromCoord

Plays a sound from a place in the world.

```lua
PlaySoundFromCoord(soundId: integer, name: string, x: number, y: number, z: number, set: string, networked?: boolean, range?: integer, p8?: boolean): void
```

## Parameters

- `soundId` (integer): -1, or a number from GetSoundId to follow it.
- `name` (string): The sound.
- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `set` (string): The set of the sound.
- `networked` (boolean): Read and ignored.
- `range` (integer): Read and ignored.
- `p8` (boolean): Read and ignored.

## Returns

No return value.

## Notes

Client only. A sound of the game, with its set. A known menu sound of the previous game plays the one of the game; another plays nothing. Only this player hears it. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
PlaySoundFromCoord(-1, 'BACK', 120.0, -40.0, 8.0, 'HUD_FRONTEND_DEFAULT_SOUNDSET', false, 20, false)
```

See also: PlaySoundFromEntity, PlaySoundFrontend
