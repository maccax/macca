---
name: RevivePerschar
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# RevivePerschar

Requests revival of a persistent character and reports the result.

```lua
RevivePerschar(perschar: Perschar): boolean
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

Whether the requested change was accepted.

## Notes

Client only.

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead
