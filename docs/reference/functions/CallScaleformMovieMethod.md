---
name: CallScaleformMovieMethod
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# CallScaleformMovieMethod

Calls a method that takes no parameter.

```lua
CallScaleformMovieMethod(movie: integer, method: string): void
```

## Parameters

- `movie` (integer): The number given by RequestScaleformMovie.
- `method` (string): The method.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
CallScaleformMovieMethod(movie, 'CLEAR_ALL')
```

See also: BeginScaleformMovieMethod
