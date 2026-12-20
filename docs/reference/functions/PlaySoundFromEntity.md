---
name: PlaySoundFromEntity
kind: function
category: AUDIO
status: stable
confidence: verified
---

# PlaySoundFromEntity

Plays a sound from something that moves.

```lua
PlaySoundFromEntity(soundId: integer, name: string, entity: Entity, set: string, networked?: boolean, p5?: integer): void
```

## Parameters

- `soundId` (integer): -1, or a number from GetSoundId to follow it.
- `name` (string): The sound.
- `entity` (Entity): The entity.
- `set` (string): The set of the sound.
- `networked` (boolean): Read and ignored.
- `p5` (integer): Read and ignored.

## Returns

No return value.

## Notes

Client only. A sound of the game, with its set. A known menu sound of the previous game plays the one of the game; another plays nothing. Only this player hears it. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
PlaySoundFromEntity(-1, 'SELECT', vehicle, 'HUD_FRONTEND_DEFAULT_SOUNDSET', false, 0)
```

See also: PlaySoundFromCoord, PlaySoundFrontend
