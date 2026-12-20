---
name: DrawScaleformMovieFullscreenMasked
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# DrawScaleformMovieFullscreenMasked

Draws two movies, for this frame.

```lua
DrawScaleformMovieFullscreenMasked(movie: integer, mask: integer, r: integer, g: integer, b: integer, a: integer): void
```

## Parameters

- `movie` (integer): The number given by RequestScaleformMovie.
- `mask` (integer): A second movie, drawn too.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.

## Returns

No return value.

## Notes

Client only. To call at every frame. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
DrawScaleformMovieFullscreenMasked(movie, other, 255, 255, 255, 255)
```

See also: DrawScaleformMovieFullscreen
