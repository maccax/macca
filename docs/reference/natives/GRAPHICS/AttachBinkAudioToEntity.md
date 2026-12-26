---
name: AttachBinkAudioToEntity
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AttachBinkAudioToEntity

Makes the sound of a movie of the game come from an entity.

```lua
AttachBinkAudioToEntity(movie: integer, entity: Entity, speaker: Hash): void
```

## Parameters

- `movie` (integer): Number of the movie, from SetBinkMovie.
- `entity` (Entity): What the sound comes from, a television for example.
- `speaker` (Hash): The kind of speaker, by its hash: 0x05D79562 is the one the game gives to a television.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AttachBinkAudioToEntity(0, PlayerPedId(), speaker)
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie
