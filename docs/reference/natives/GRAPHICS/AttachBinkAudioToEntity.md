---
name: AttachBinkAudioToEntity
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AttachBinkAudioToEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- client: the sound comes from this television
local function from(movie, tv)
    AttachBinkAudioToEntity(movie, tv, 0x05D79562)
end
```

See also: SetBinkMovie, PlayBinkMovie, DrawRectRt, GetBinkMovieState, GetBinkMovieTime, SetBinkMovieTime, StopBinkMovie, ReleaseBinkMovie
