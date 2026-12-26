---
name: SetBinkMovieOnScreenById
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetBinkMovieOnScreenById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Assigns a movie to a screen by identifier or detaches it with -1. The result reports whether the request could be submitted.

```lua
SetBinkMovieOnScreenById(targetId: int64, screen: integer, movie: integer): boolean
```

## Parameters

- `targetId` (int64): Display target identifier.
- `screen` (integer): Screen index on the target, 0 observed.
- `movie` (integer): Valid movie handle or -1 to detach it.

## Returns

Assigns a movie to a screen by identifier or detaches it with -1. The result reports whether the request could be submitted.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- targetId: display target identifier
-- screen: screen index on the target, 0 observed
-- movie: valid movie handle or -1 to detach it
print(SetBinkMovieOnScreenById(targetId, screen, movie))
```
