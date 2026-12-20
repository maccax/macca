---
name: GetRenderedCharacterHeight
kind: function
category: HUD
status: stable
confidence: strong
---

# GetRenderedCharacterHeight

Gives the height of a letter.

```lua
GetRenderedCharacterHeight(size: number, font?: integer): number
```

## Parameters

- `size` (number): The size given to SetTextScale.
- `font` (integer): Read and ignored.

## Returns

The height, as a part of the screen.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Built from natives that work in game; not tried on its own.

## Example

```lua
local height = GetRenderedCharacterHeight(0.35, 4)
```

See also: SetTextScale
