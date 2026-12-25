---
name: AddOrUpdateRequestCodePair
kind: native
category: PERSCHAR
status: experimental
confidence: probable
---

# AddOrUpdateRequestCodePair

Adds or updates a code pair in a request. The low word must be nonzero. An invalid token returns false.

```lua
AddOrUpdateRequestCodePair(requestId: integer, codePair: int64): boolean
```

## Parameters

- `requestId` (integer): Valid request token whose low sixteen bits differ from 65535.
- `codePair` (int64): Two 32-bit codes, first code in the low word.

## Returns

Adds or updates a code pair in a request. The low word must be nonzero. An invalid token returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- requestId: valid request token whose low sixteen bits differ from 65535
-- codePair: two 32-bit codes, first code in the low word
print(AddOrUpdateRequestCodePair(requestId, codePair))
```
