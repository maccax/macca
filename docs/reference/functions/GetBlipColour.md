---
name: GetBlipColour
kind: function
category: MAP
status: stable
confidence: verified
---

# GetBlipColour

Gives the colour this resource put on a blip.

```lua
GetBlipColour(blip: integer): integer
```

## Parameters

- `blip` (integer): The blip.

## Returns

The number given to SetBlipColour, or 0.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetBlipColour(blip))
```

See also: SetBlipColour
