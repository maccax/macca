---
name: RequestEntityPhysicsLinkRemoval
kind: native
category: EVENT
status: experimental
confidence: verified
---

# RequestEntityPhysicsLinkRemoval

Requests removal of a live physics link. A stale handle is ignored if its generation differs.

```lua
RequestEntityPhysicsLinkRemoval(physicsTicket: uint32): void
```

## Parameters

- `physicsTicket` (uint32): Full physics registration ID, with a low sixteen-bit index and a high sixteen-bit generation.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestEntityPhysicsLinkRemoval(physicsTicket)
```
