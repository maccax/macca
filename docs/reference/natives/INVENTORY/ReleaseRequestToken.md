---
name: ReleaseRequestToken
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# ReleaseRequestToken

Looks up a request token and releases its entry under a lock when valid. A token whose low 16 bits are all set is ignored.

```lua
ReleaseRequestToken(requestId: integer): void
```

## Parameters

- `requestId` (integer): Token obtained from the corresponding request pool.

## Returns

No return value.

## Notes

Experimental client call.
