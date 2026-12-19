---
name: ClearConversationHistory
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ClearConversationHistory

Clears the recorded conversation history.

```lua
ClearConversationHistory(): void
```

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearConversationHistory()
```
