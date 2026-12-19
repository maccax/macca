---
name: CreatePlayerActionFromDescriptors
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# CreatePlayerActionFromDescriptors

Creates a player action from a target descriptor and an action descriptor. Returns the new action identifier, or zero on failure.

```lua
CreatePlayerActionFromDescriptors(targetDescriptor: bytes[40], actionDescriptor: bytes[104]): integer
```

## Parameters

- `targetDescriptor` (bytes[40]): Target reference, position and targeting mode.
- `actionDescriptor` (bytes[104]): Action type, references and settings.

## Returns

Returns the new action identifier, or zero on failure.

## Notes

Client only.
