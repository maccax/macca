---
name: SetBlipAlpha
kind: function
category: MAP
status: stable
confidence: verified
---

# SetBlipAlpha

Sets the opacity of a blip.

```lua
SetBlipAlpha(blip: integer, alpha: integer): void
```

## Parameters

- `blip` (integer): The blip.
- `alpha` (integer): From 0 (invisible) to 255.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetBlipAlpha(blip, 128)
```

See also: SetBlipColour, GetBlipAlpha
