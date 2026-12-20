---
name: UiFeedRemoveMessage
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedRemoveMessage

Removes a message before its time.

```lua
UiFeedRemoveMessage(channel: integer, messageId: integer): void
```

## Parameters

- `channel` (integer): The channel of the function that posted it: 1 central, 2 scene, 3 update, 4 help, 6 mission, 11 ticker, 12 toast.
- `messageId` (integer): What that function returned.

## Returns

No return value.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
local id = UiFeedPostTicker('Hold on', -1)
Wait(10000)
UiFeedRemoveMessage(11, id)
```

See also: UiFeedPostTicker, UiFeedPostToast
