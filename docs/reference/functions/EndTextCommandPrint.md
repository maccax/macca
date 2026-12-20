---
name: EndTextCommandPrint
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandPrint

Shows a subtitle, at the bottom of the screen.

```lua
EndTextCommandPrint(duration: integer, now?: boolean): void
```

## Parameters

- `duration` (integer): Milliseconds.
- `now` (boolean): Read and ignored: it always shows at once.

## Returns

No return value.

## Notes

Client only. One subtitle for all the resources: the last one wins. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
BeginTextCommandPrint('STRING')
AddTextComponentSubstringPlayerName('Follow the ~y~yellow car~s~.')
EndTextCommandPrint(5000, true)
```

See also: BeginTextCommandPrint, ClearPrints
