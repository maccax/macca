---
name: AddPerscharRemovalRequest
kind: native
category: PED
status: experimental
confidence: strong
---

# AddPerscharRemovalRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
