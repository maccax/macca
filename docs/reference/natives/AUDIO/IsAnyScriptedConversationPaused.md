---
name: IsAnyScriptedConversationPaused
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# IsAnyScriptedConversationPaused

Checks whether any scripted conversation in the selected scope has reached paused playback status.

```lua
IsAnyScriptedConversationPaused(currentScriptOnly: boolean): boolean
```

## Parameters

- `currentScriptOnly` (boolean): True for conversations owned by the current script, false for all scripts.

## Returns

Checks whether any scripted conversation in the selected scope has reached paused playback status.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsAnyScriptedConversationPaused(currentScriptOnly)
```
