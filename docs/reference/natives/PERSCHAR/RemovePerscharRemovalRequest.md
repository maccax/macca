---
name: RemovePerscharRemovalRequest
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# RemovePerscharRemovalRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
