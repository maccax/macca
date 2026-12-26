---
name: ClearPerscharRemovalOverride
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# ClearPerscharRemovalOverride

Clears the independent persistent character removal override without emptying keyed requests.

```lua
ClearPerscharRemovalOverride(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPerscharRemovalOverride(characterHash)
```
