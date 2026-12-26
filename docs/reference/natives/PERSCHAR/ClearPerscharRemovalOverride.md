---
name: ClearPerscharRemovalOverride
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# ClearPerscharRemovalOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the independent persistent character removal override without emptying keyed requests.

```lua
ClearPerscharRemovalOverride(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPerscharRemovalOverride(characterHash)
```
