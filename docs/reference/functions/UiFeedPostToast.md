---
name: UiFeedPostToast
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedPostToast

Shows a notification: a title and a text in a frame.

```lua
UiFeedPostToast(title: string, description: string?, seconds?: number): integer
```

## Parameters

- `title` (string): The title.
- `description` (string): The text below; nil for none.
- `seconds` (number): How long it stays, 5 by default; -1 keeps it until UiFeedRemoveMessage, or until the resource stops.

## Returns

The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.

## Notes

Client only. On the right. Without a picture for now. Its channel is 12. A number does not promise that it shows: the game queues its messages and can drop one. Seen in game on 20/12/2026.

## Example

```lua
UiFeedPostToast('Garage', 'Your vehicle is ready', 5)
```

See also: UiFeedPostTicker, UiFeedRemoveMessage
