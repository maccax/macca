---
name: ReleasePlayerInteractionEntry
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ReleasePlayerInteractionEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases an interaction entry by value. The caller's variable keeps its old number.

```lua
ReleasePlayerInteractionEntry(interactionId: uint32): void
```

## Parameters

- `interactionId` (uint32): Interaction ID returned on creation.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- interactionId: interaction ID returned on creation
ReleasePlayerInteractionEntry(interactionId)
```
