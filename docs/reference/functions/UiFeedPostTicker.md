---
name: UiFeedPostTicker
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedPostTicker

Shows a short line at the side of the screen.

```lua
UiFeedPostTicker(text: string, seconds?: number): integer
```

## Parameters

- `text` (string): The text.
- `seconds` (number): How long it stays, 5 by default; -1 keeps it until UiFeedRemoveMessage, or until the resource stops.

## Returns

The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.

## Notes

Client only. On the right, over the picture, without a frame. Its channel is 11. A number does not promise that it shows: the game queues its messages and can drop one. Seen in game on 20/12/2026.

## Example

```lua
UiFeedPostTicker('Map updated', 4)
```

See also: UiFeedPostToast, UiFeedRemoveMessage
