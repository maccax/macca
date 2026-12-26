---
name: SetBinkMovieOnScreenById
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# SetBinkMovieOnScreenById

Assigns a movie to a screen by identifier or detaches it with -1. The result reports whether the request could be submitted.

```lua
SetBinkMovieOnScreenById(targetId: int64, screen: integer, movie: integer): boolean
```

## Parameters

- `targetId` (int64): Display target identifier.
- `screen` (integer): Screen index on the target, 0 observed.
- `movie` (integer): Valid movie handle or -1 to detach it.

## Returns

True if the screen assignment or detachment request could be submitted.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetBinkMovieOnScreenById(0, 0, 0))
```
