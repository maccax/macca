---
name: EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon
kind: function
category: HUD
status: stable
confidence: strong
---

# EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon

The same as EndTextCommandThefeedPostMessagetext; what follows is read and ignored.

```lua
EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon(dict: string, name: string, flash: boolean, icon: integer, sender: string, subject: string): integer
```

## Parameters

- `dict` (string): Read and ignored: the portraits of the previous game are not in the game.
- `name` (string): Read and ignored.
- `flash` (boolean): Read and ignored.
- `icon` (integer): Read and ignored.
- `sender` (string): Who speaks, in bold.
- `subject` (string): The line below.

## Returns

Its number.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
EndTextCommandThefeedPostMessagetextWithCrewTagAndAdditionalIcon('', '', false, 1, 'Garage', 'Your order', 1.0)
```

See also: EndTextCommandThefeedPostMessagetext
