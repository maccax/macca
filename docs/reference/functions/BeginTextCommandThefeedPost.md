---
name: BeginTextCommandThefeedPost
kind: function
category: HUD
status: stable
confidence: verified
---

# BeginTextCommandThefeedPost

Starts a notification.

```lua
BeginTextCommandThefeedPost(label: string): void
```

## Parameters

- `label` (string): STRING, a name given to AddTextEntry, or a label of the game.

## Returns

No return value.

## Notes

Client only. SetNotificationTextEntry is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
BeginTextCommandThefeedPost('STRING')
AddTextComponentSubstringPlayerName('Your ~g~garage~s~ is open.')
EndTextCommandThefeedPostTicker(false, true)
```

See also: EndTextCommandThefeedPostTicker, EndTextCommandThefeedPostMessagetext
