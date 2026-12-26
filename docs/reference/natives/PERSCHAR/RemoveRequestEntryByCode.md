---
name: RemoveRequestEntryByCode
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# RemoveRequestEntryByCode

Attempts to remove an entry from the request and reports success.

```lua
RemoveRequestEntryByCode(requestId: integer, lookupCode: uint32): boolean
```

## Parameters

- `requestId` (integer): Active request token.
- `lookupCode` (uint32): Nonzero entry code.

## Returns

True if the entry was removed from the request.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RemoveRequestEntryByCode(0, 0))
```
