---
name: EndScaleformMovieMethodReturnValue
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# EndScaleformMovieMethodReturnValue

Sends the call, for a movie that answers. The movies of Macca never do.

```lua
EndScaleformMovieMethodReturnValue(): integer
```

## Returns

Always 1.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
local answer = EndScaleformMovieMethodReturnValue()
```

See also: IsScaleformMovieMethodReturnValueReady
