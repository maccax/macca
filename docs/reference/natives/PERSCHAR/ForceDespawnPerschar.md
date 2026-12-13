---
name: ForceDespawnPerschar
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# ForceDespawnPerschar

Requests removal of the persistent character's spawned world ped.

```lua
ForceDespawnPerschar(perschar: Perschar): void
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

No return value.

## Notes

Client only.

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, IsPersistentCharacterDead, RevivePerschar
