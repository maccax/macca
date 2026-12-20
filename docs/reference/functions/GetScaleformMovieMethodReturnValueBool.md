---
name: GetScaleformMovieMethodReturnValueBool
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# GetScaleformMovieMethodReturnValueBool

Reads the answer of a movie.

```lua
GetScaleformMovieMethodReturnValueBool(answer: integer): boolean
```

## Parameters

- `answer` (integer): From EndScaleformMovieMethodReturnValue.

## Returns

Always false.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(GetScaleformMovieMethodReturnValueBool(answer))
```

See also: EndScaleformMovieMethodReturnValue
