---
name: CreateScriptedConversationWithVariant
kind: native
category: AUDIO
status: stable
confidence: verified
---

# CreateScriptedConversationWithVariant

Looks up the creation key and requests the conversation with the selected variant. A missing key causes failure.

```lua
CreateScriptedConversationWithVariant(conversationId: integer, variant: integer): boolean
```

## Parameters

- `conversationId` (integer): Identifier used to look up the creation key.
- `variant` (integer): Creation variant, zero for the default.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateScriptedConversationWithVariant(0, 0))
```
