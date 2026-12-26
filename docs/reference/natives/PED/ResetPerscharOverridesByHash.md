---
name: ResetPerscharOverridesByHash
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPerscharOverridesByHash(characterHash)
```
