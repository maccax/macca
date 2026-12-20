---
name: GetBlipAlpha
kind: function
category: MAP
status: stable
confidence: verified
---

# GetBlipAlpha

Gives the opacity this resource put on a blip.

```lua
GetBlipAlpha(blip: integer): integer
```

## Parameters

- `blip` (integer): The blip.

## Returns

The value given to SetBlipAlpha, or 255.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetBlipAlpha(blip))
```

See also: SetBlipAlpha
