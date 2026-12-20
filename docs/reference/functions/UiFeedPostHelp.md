---
name: UiFeedPostHelp
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedPostHelp

Shows a piece of advice, without a button.

```lua
UiFeedPostHelp(text: string, seconds?: number): integer
```

## Parameters

- `text` (string): The text.
- `seconds` (number): How long it stays, 5 by default; -1 keeps it until UiFeedRemoveMessage, or until the resource stops.

## Returns

The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.

## Notes

Client only. To offer an action, use a prompt (UiPromptRegisterBegin) instead. Its channel is 4. A number does not promise that it shows: the game queues its messages and can drop one. Seen in game on 20/12/2026.

## Example

```lua
UiFeedPostHelp('Get closer to the gate', 5)
```

See also: UiPromptRegisterBegin, UiPromptSetLiteralText, UiFeedRemoveMessage
