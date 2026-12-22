---
name: RemovePerscharRemovalRequest
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# RemovePerscharRemovalRequest

Withdraws a persistent character removal request. Other keys and the independent override remain active.

```lua
RemovePerscharRemovalRequest(characterHash: Hash, perscharToken: integer): void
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
RemovePerscharRemovalRequest(characterHash, perscharToken)
```
