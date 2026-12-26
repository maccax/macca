---
name: IsAnyScriptedConversationLoaded
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# IsAnyScriptedConversationLoaded

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether at least one scripted conversation is loaded in the selected scope.

```lua
IsAnyScriptedConversationLoaded(currentScriptOnly: boolean): boolean
```

## Parameters

- `currentScriptOnly` (boolean): True for conversations owned by the current script, false for all scripts.

## Returns

Checks whether at least one scripted conversation is loaded in the selected scope.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsAnyScriptedConversationLoaded(currentScriptOnly)
```
