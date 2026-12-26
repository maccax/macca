---
name: ResolveRegisteredCharacterHash
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# ResolveRegisteredCharacterHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resolves the registered character key. An unmatched key returns zero.

```lua
ResolveRegisteredCharacterHash(characterHash: Hash): Hash
```

## Parameters

- `characterHash` (Hash): Persistent character key.

## Returns

Resolves the registered character key. An unmatched key returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
print(ResolveRegisteredCharacterHash(characterHash))
```
