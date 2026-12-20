---
name: UiFeedPostCentral
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedPostCentral

Shows a big message in the middle of the screen, as when a mission ends.

```lua
UiFeedPostCentral(header: string, text: string, subtext: string?, seconds?: number): integer
```

## Parameters

- `header` (string): The line above.
- `text` (string): The big text.
- `subtext` (string): The line below; nil for none.
- `seconds` (number): How long it stays, 5 by default; -1 keeps it until UiFeedRemoveMessage, or until the resource stops.

## Returns

The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.

## Notes

Client only. In capitals, at the top. Its channel is 1. A number does not promise that it shows: the game queues its messages and can drop one. Seen in game on 20/12/2026.

## Example

```lua
UiFeedPostCentral('MISSION', 'Passed', 'Go back to the garage', 5)
```

See also: UiFeedPostMission, UiFeedPostGameUpdate, UiFeedRemoveMessage
