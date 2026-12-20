---
name: DrawScaleformMovie
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawScaleformMovie

Draws a movie, for this frame. Each movie of Macca has its own place on the screen.

```lua
DrawScaleformMovie(movie: integer, x: number, y: number, width: number, height: number, r: integer, g: integer, b: integer, a: integer, p9?: integer): void
```

## Parameters

- `movie` (integer): The number given by RequestScaleformMovie.
- `x` (number): Read and ignored.
- `y` (number): Read and ignored.
- `width` (number): Read and ignored.
- `height` (number): Read and ignored.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.
- `p9` (integer): Read and ignored.

## Returns

No return value.

## Notes

Client only. To call at every frame. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
DrawScaleformMovie(movie, 0.5, 0.5, 1.0, 1.0, 255, 255, 255, 255, 0)
```

See also: DrawScaleformMovieFullscreen
