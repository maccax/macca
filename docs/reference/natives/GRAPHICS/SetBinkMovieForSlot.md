---
name: SetBinkMovieForSlot
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetBinkMovieForSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Prepares a Bink movie for a slot. Returns a playback handle or -1 on failure.

```lua
SetBinkMovieForSlot(slot: integer, movie: Hash, variant: integer, startSeconds: number, parameter: number, option: boolean): integer
```

## Parameters

- `slot` (integer): Reserved slot from 0 to 7.
- `movie` (Hash): Hash of the movie to prepare.
- `variant` (integer): Variant passed to movie creation.
- `startSeconds` (number): Start time in seconds as in SetBinkMovie.
- `parameter` (number): Second float stored with the request, exact effect unknown.
- `option` (boolean): Stored movie option, exact role not confirmed yet.

## Returns

Prepares a Bink movie for a slot. Returns a playback handle or -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- slot: reserved slot from 0 to 7
-- movie: hash of the movie to prepare
-- variant: variant passed to movie creation
print(SetBinkMovieForSlot(slot, movie, variant, 1.0, 1.0, true))
```
