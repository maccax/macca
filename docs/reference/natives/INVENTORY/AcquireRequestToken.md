---
name: AcquireRequestToken
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# AcquireRequestToken

Acquires a class-6 request slot from a locked pool and returns its token.

```lua
AcquireRequestToken(): uint32
```

## Returns

Token for a class-6 request slot.

## Notes

Client only. The client has no matching result marker. This call discards the result. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AcquireRequestToken())
```
