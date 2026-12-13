---
name: IsAnyConversationPlaying
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsAnyConversationPlaying

Tests for a playing conversation, optionally restricted to the current script.

```lua
IsAnyConversationPlaying(currentScriptOnly: boolean): boolean
```

## Parameters

- `currentScriptOnly` (boolean): True supplies the current script identifier to the conversation search. False searches with a zero script filter. Observed examples include false, true.

## Returns

Tests for a playing conversation, optionally restricted to the current script.

## Notes

Client only.
