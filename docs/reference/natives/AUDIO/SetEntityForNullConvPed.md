---
name: SetEntityForNullConvPed
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SetEntityForNullConvPed

Assigns an entity to an otherwise unassigned conversation speaker.

```lua
SetEntityForNullConvPed(conversation: integer, speaker: integer, entity: Entity): void
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.
- `speaker` (integer): Slot or key identifying one speaker within the conversation.
- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

No direct return value.

## Notes

Client only.
