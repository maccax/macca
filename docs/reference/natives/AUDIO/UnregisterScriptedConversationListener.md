---
name: UnregisterScriptedConversationListener
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# UnregisterScriptedConversationListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes a conversation listener by ID. Returns false for a missing conversation or an ID of minus one. A previously removed ID may still return true.

```lua
UnregisterScriptedConversationListener(conversation: Hash, listenerId: integer): boolean
```

## Parameters

- `conversation` (Hash): Key of an existing scripted conversation.
- `listenerId` (integer): ID returned when the listener was registered.

## Returns

Removes a conversation listener by ID. Returns false for a missing conversation or an ID of minus one. A previously removed ID may still return true.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UnregisterScriptedConversationListener(conversation, listenerId)
```
