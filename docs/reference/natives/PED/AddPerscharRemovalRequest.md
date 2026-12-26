---
name: AddPerscharRemovalRequest
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPerscharRemovalRequest(characterHash, 0)
```
