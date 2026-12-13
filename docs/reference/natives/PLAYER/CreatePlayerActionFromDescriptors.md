---
name: CreatePlayerActionFromDescriptors
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# CreatePlayerActionFromDescriptors

Creates a player action from a target descriptor and an action descriptor. Returns the new action identifier, or zero on failure.

```lua
CreatePlayerActionFromDescriptors(targetDescriptor: input buffer, actionDescriptor: input buffer): integer
```

## Parameters

- `targetDescriptor` (input buffer): Readable script-owned storage. A matching buffer binding is required.
- `actionDescriptor` (input buffer): Readable script-owned storage. A matching buffer binding is required.

## Returns

Returns the new action identifier, or zero on failure.

## Notes

Wait for a verified binding before invoking it.
