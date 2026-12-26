---
name: ReleasePlayerInteractionHandle
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ReleasePlayerInteractionHandle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
