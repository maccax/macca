---
name: ResolveRegisteredCharacterHash
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# ResolveRegisteredCharacterHash

Resolves the registered character key. An unmatched key returns zero.

```lua
ResolveRegisteredCharacterHash(characterHash: Hash): Hash
```

## Parameters

- `characterHash` (Hash): Persistent character key.

## Returns

The registered character key, or 0 if no key matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ResolveRegisteredCharacterHash(characterHash))
```
