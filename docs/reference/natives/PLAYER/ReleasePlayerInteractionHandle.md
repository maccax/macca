---
name: ReleasePlayerInteractionHandle
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ReleasePlayerInteractionHandle

Releases the interaction handle passed by reference.

```lua
ReleasePlayerInteractionHandle(handleRef: Entity): void
```

## Parameters

- `handleRef` (Entity): Writable integer containing the handle to release.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- handleRef: writable integer containing the handle to release
ReleasePlayerInteractionHandle(handleRef)
```
