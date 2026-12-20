---
name: UiFeedPostCinematicTicker
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedPostCinematicTicker

Shows a short line during a scene.

```lua
UiFeedPostCinematicTicker(text: string, seconds?: number): integer
```

## Parameters

- `text` (string): The text.
- `seconds` (number): How long it stays, 5 by default; -1 keeps it until UiFeedRemoveMessage, or until the resource stops.

## Returns

The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.

## Notes

Client only. The same line as UiFeedPostTicker, on the channel of the scenes. Its channel is 2. A number does not promise that it shows: the game queues its messages and can drop one. Seen in game on 20/12/2026.

## Example

```lua
UiFeedPostCinematicTicker('Later that night', 4)
```

See also: UiFeedPostTicker, UiFeedRemoveMessage
