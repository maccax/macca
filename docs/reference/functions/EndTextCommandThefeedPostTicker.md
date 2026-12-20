---
name: EndTextCommandThefeedPostTicker
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandThefeedPostTicker

Shows the notification for 7 seconds, at the bottom left, above the minimap.

```lua
EndTextCommandThefeedPostTicker(blink?: boolean, brief?: boolean): integer
```

## Parameters

- `blink` (boolean): Read and ignored.
- `brief` (boolean): Read and ignored.

## Returns

Its number, for ThefeedRemoveItem.

## Notes

Client only. Six at most are on the screen; the oldest goes first. DrawNotification is the old name. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
BeginTextCommandThefeedPost('STRING')
AddTextComponentSubstringPlayerName('Saved.')
EndTextCommandThefeedPostTicker(false, true)
```

See also: BeginTextCommandThefeedPost, ThefeedRemoveItem
