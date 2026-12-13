---
name: IsPersistentCharacterValid
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# IsPersistentCharacterValid

Checks whether the persistent-character record can be resolved.

```lua
IsPersistentCharacterValid(perschar: Perschar): boolean
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

true if the persistent-character record can be resolved, otherwise false.

## Notes

Client only.

See also: CreatePersistentCharacter, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead, RevivePerschar
