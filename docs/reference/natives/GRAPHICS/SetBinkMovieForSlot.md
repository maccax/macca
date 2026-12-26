---
name: SetBinkMovieForSlot
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetBinkMovieForSlot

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

The video playback handle for the slot, or -1 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetBinkMovieForSlot(0, movie, 0, 1.0, 1.0, true))
```
