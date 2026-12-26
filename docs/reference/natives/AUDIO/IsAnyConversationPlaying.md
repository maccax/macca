---
name: IsAnyConversationPlaying
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsAnyConversationPlaying

Tests for a playing conversation, optionally restricted to the current script.

```lua
IsAnyConversationPlaying(currentScriptOnly: boolean): boolean
```

## Parameters

- `currentScriptOnly` (boolean): True supplies the current script identifier to the conversation search. False searches with a zero script filter. Seen in the game: false, true.

## Returns

True if a conversation is playing, restricted to the current script if requested.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAnyConversationPlaying(true))
```
