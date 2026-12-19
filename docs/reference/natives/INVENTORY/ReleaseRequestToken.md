---
name: ReleaseRequestToken
kind: native
category: INVENTORY
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseRequestToken(0)
```
