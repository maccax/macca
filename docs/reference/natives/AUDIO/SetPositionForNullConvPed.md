---
name: SetPositionForNullConvPed
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SetPositionForNullConvPed

Assigns a world position to an unassigned conversation speaker.

```lua
SetPositionForNullConvPed(conversation: integer, speaker: integer, position: vector3): void
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.
- `speaker` (integer): Slot or key identifying one speaker within the conversation.
- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

No direct return value.

## Notes

Client only.
