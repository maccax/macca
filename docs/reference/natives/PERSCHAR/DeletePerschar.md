---
name: DeletePerschar
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# DeletePerschar

Deletes a persistent-character record.

```lua
DeletePerschar(perschar: Perschar): void
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

No return value.

## Notes

Client only.

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead
