---
name: AddPerscharRemovalRequest
kind: native
category: PED
status: experimental
confidence: strong
---

# AddPerscharRemovalRequest

Adds a removal request for a persistent character. Reusing a key does not add a duplicate.

```lua
AddPerscharRemovalRequest(characterHash: Hash, perscharToken: integer): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `perscharToken` (integer): Request key to keep for releasing the same request.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddPerscharRemovalRequest(characterHash, perscharToken)
```
