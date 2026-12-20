---
name: GetScaleformMovieMethodReturnValueInt
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# GetScaleformMovieMethodReturnValueInt

Reads the answer of a movie.

```lua
GetScaleformMovieMethodReturnValueInt(answer: integer): integer
```

## Parameters

- `answer` (integer): From EndScaleformMovieMethodReturnValue.

## Returns

Always 0.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(GetScaleformMovieMethodReturnValueInt(answer))
```

See also: EndScaleformMovieMethodReturnValue
