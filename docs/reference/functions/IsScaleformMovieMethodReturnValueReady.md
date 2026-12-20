---
name: IsScaleformMovieMethodReturnValueReady
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# IsScaleformMovieMethodReturnValueReady

Tells whether the answer of a movie is there.

```lua
IsScaleformMovieMethodReturnValueReady(answer: integer): boolean
```

## Parameters

- `answer` (integer): From EndScaleformMovieMethodReturnValue.

## Returns

Always true.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(IsScaleformMovieMethodReturnValueReady(answer))
```

See also: EndScaleformMovieMethodReturnValue
