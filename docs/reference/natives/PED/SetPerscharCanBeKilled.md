---
name: SetPerscharCanBeKilled
kind: native
category: PED
status: experimental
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

Client only.
