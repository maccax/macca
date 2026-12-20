---
name: EndTextCommandThefeedPostMessagetext
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandThefeedPostMessagetext

Shows the notification as a message from somebody.

```lua
EndTextCommandThefeedPostMessagetext(dict: string, name: string, flash: boolean, icon: integer, sender: string, subject: string): integer
```

## Parameters

- `dict` (string): Read and ignored: the portraits of the previous game are not in the game.
- `name` (string): Read and ignored.
- `flash` (boolean): Read and ignored.
- `icon` (integer): Read and ignored.
- `sender` (string): Who speaks, in bold.
- `subject` (string): The line below.

## Returns

Its number, for ThefeedRemoveItem.

## Notes

Client only. SetNotificationMessage is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
BeginTextCommandThefeedPost('STRING')
AddTextComponentSubstringPlayerName('The car is ready.')
EndTextCommandThefeedPostMessagetext('CHAR_LS_CUSTOMS', 'CHAR_LS_CUSTOMS', false, 1, 'Garage', '~y~Your order')
```

See also: BeginTextCommandThefeedPost, EndTextCommandThefeedPostTicker
