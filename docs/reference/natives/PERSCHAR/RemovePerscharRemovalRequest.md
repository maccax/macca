---
name: RemovePerscharRemovalRequest
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePerscharRemovalRequest(characterHash, 0)
```
