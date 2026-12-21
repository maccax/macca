---
name: HasAnyScriptedConversation
kind: native
category: AUDIO
status: stable
confidence: verified
---

# HasAnyScriptedConversation

Checks whether at least one scripted conversation is registered, regardless of playback state.

```lua
HasAnyScriptedConversation(currentScriptOnly: boolean): boolean
```

## Parameters

- `currentScriptOnly` (boolean): True for conversations owned by the current script, false for all scripts.

## Returns

Checks whether at least one scripted conversation is registered, regardless of playback state.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasAnyScriptedConversation(true))
```
