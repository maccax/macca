---
name: AcquireRequestToken
kind: native
category: INVENTORY
status: experimental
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

Experimental client call. The client has no matching result marker. This call discards the result.
