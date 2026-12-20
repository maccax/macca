---
name: GetScaleformMovieMethodReturnValueString
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# GetScaleformMovieMethodReturnValueString

Reads the answer of a movie.

```lua
GetScaleformMovieMethodReturnValueString(answer: integer): string
```

## Parameters

- `answer` (integer): From EndScaleformMovieMethodReturnValue.

## Returns

Always an empty text.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(GetScaleformMovieMethodReturnValueString(answer))
```

See also: EndScaleformMovieMethodReturnValue
