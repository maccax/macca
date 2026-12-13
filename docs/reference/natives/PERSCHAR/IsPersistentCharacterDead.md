---
name: IsPersistentCharacterDead
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# IsPersistentCharacterDead

Checks whether the persistent character is dead.

```lua
IsPersistentCharacterDead(perschar: Perschar): boolean
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

true if the persistent character is dead, otherwise false.

## Notes

Client only.

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, RevivePerschar
