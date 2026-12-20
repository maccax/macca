---
name: SetBlipDisplay
kind: function
category: MAP
status: stable
confidence: verified
---

# SetBlipDisplay

Chooses where a blip shows.

```lua
SetBlipDisplay(blip: integer, display: integer): void
```

## Parameters

- `blip` (integer): The blip.
- `display` (integer): 0: nowhere. 3 or 4: the map only. 5 or 9: the radar only. 2, 6, 8 or 10: both.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetBlipDisplay(blip, 4) -- not on the radar
```

See also: SetBlipAsShortRange, SetBlipAlpha
