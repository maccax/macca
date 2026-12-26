---
name: ReleasePlayerInteractionEntry
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ReleasePlayerInteractionEntry

Releases an interaction entry by value. The caller's variable keeps its old number.

```lua
ReleasePlayerInteractionEntry(interactionId: uint32): void
```

## Parameters

- `interactionId` (uint32): Interaction ID returned on creation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleasePlayerInteractionEntry(0)
```
