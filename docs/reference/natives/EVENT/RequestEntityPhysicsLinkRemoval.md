---
name: RequestEntityPhysicsLinkRemoval
kind: native
category: EVENT
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestEntityPhysicsLinkRemoval(0)
```
