---
name: IsAnyScriptedConversationPaused
kind: native
category: AUDIO
status: stable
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

True if at least one scripted conversation is paused within the selected scope.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAnyScriptedConversationPaused(true))
```
