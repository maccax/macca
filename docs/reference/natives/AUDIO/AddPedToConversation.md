---
name: AddPedToConversation
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# AddPedToConversation

Assigns a ped to a speaker in the selected conversation.

```lua
AddPedToConversation(conversation: integer, ped: Ped, speaker: integer): void
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.
- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `speaker` (integer): Slot or key identifying one speaker within the conversation.

## Returns

No direct return value.

## Notes

Client only.
