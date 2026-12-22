---
name: ResetPerscharOverridesByHash
kind: native
category: PED
status: experimental
confidence: strong
---

# ResetPerscharOverridesByHash

Resets several overrides on the persistent character identified by hash.

```lua
ResetPerscharOverridesByHash(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetPerscharOverridesByHash(characterHash)
```
