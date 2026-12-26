---
name: UnregisterScriptedConversationListener
kind: native
category: AUDIO
status: stable
confidence: strong
---

# UnregisterScriptedConversationListener

Removes a conversation listener by ID. Returns false for a missing conversation or an ID of minus one. A previously removed ID may still return true.

```lua
UnregisterScriptedConversationListener(conversation: Hash, listenerId: integer): boolean
```

## Parameters

- `conversation` (Hash): Key of an existing scripted conversation.
- `listenerId` (integer): ID returned when the listener was registered.

## Returns

True if the listener ID is accepted even after removal, false for a missing conversation or ID -1.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UnregisterScriptedConversationListener(conversation, 0))
```
