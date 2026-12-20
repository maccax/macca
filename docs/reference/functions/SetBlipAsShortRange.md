---
name: SetBlipAsShortRange
kind: function
category: MAP
status: stable
confidence: strong
---

# SetBlipAsShortRange

Shows a blip on the radar only when it is near.

```lua
SetBlipAsShortRange(blip: integer, short: boolean): void
```

## Parameters

- `blip` (integer): The blip.
- `short` (boolean): true: on the radar only when it is near.

## Returns

No return value.

## Notes

Client only. Called in game without error; the distance is the game's. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetBlipAsShortRange(blip, true)
```

See also: AddBlipForCoord, BlipAddModifier
