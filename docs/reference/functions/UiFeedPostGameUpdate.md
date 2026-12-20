---
name: UiFeedPostGameUpdate
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedPostGameUpdate

Shows a red banner at the top of the screen.

```lua
UiFeedPostGameUpdate(text: string, seconds?: number, style?: Hash): integer
```

## Parameters

- `text` (string): The text.
- `seconds` (number): How long it stays, 5 by default; -1 keeps it until UiFeedRemoveMessage, or until the resource stops.
- `style` (Hash): The look, one of the game; leave it out.

## Returns

The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.

## Notes

Client only. In the middle, in capitals. Its channel is 3. A number does not promise that it shows: the game queues its messages and can drop one. Seen in game on 20/12/2026.

## Example

```lua
UiFeedPostGameUpdate('Garage unlocked', 4)
```

See also: UiFeedPostCentral, UiFeedRemoveMessage
