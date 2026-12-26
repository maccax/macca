---
name: ClearConversationHistoryForTextBlock
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ClearConversationHistoryForTextBlock

Clears the conversation history associated with a text block.

```lua
ClearConversationHistoryForTextBlock(blockHash: Hash): void
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearConversationHistoryForTextBlock(blockHash)
```
