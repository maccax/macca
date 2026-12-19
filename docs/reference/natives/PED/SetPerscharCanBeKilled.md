---
name: SetPerscharCanBeKilled
kind: native
category: PED
status: stable
confidence: strong
---

# SetPerscharCanBeKilled

Changes whether a persistent character may be killed.

```lua
SetPerscharCanBeKilled(perscharHash: Hash, enabled: boolean): void
```

## Parameters

- `perscharHash` (Hash): Lookup key of the persistent character definition.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharCanBeKilled(perscharHash, true)
```
