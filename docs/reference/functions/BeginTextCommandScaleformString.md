---
name: BeginTextCommandScaleformString
kind: function
category: GRAPHICS
status: stable
confidence: strong
---

# BeginTextCommandScaleformString

Starts a text that becomes a parameter of the call.

```lua
BeginTextCommandScaleformString(label: string): void
```

## Parameters

- `label` (string): STRING, a name given to AddTextEntry, or a label of the game.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
BeginTextCommandScaleformString('STRING')
AddTextComponentSubstringPlayerName('Garage')
EndTextCommandScaleformString()
```

See also: EndTextCommandScaleformString, BeginScaleformMovieMethod
