---
name: RemoveRequestEntryByCode
kind: native
category: PERSCHAR
status: experimental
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

Attempts to remove an entry from the request and reports success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- requestId: active request token
-- lookupCode: nonzero entry code
print(RemoveRequestEntryByCode(requestId, lookupCode))
```
