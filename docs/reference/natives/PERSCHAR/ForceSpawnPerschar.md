---
name: ForceSpawnPerschar
kind: native
category: PERSCHAR
status: experimental
confidence: probable
---

# ForceSpawnPerschar

Requests the persistent character's world ped. The result can be empty while spawning.

```lua
ForceSpawnPerschar(perschar: Perschar): Ped
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

Handle of the world ped if already available, otherwise 0. The spawn request can still be pending.

## Notes

Experimental.

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceDespawnPerschar, IsPersistentCharacterDead, RevivePerschar
