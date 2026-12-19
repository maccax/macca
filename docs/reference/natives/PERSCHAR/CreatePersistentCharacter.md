---
name: CreatePersistentCharacter
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# CreatePersistentCharacter

Obtains a persistent-character record from its definition for the calling script.

```lua
CreatePersistentCharacter(characterHash: Hash): Perschar
```

## Parameters

- `characterHash` (Hash): Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record. Observed values include Player_Jason (0x072B3FF4), 0xECDE033B.

## Returns

Persistent-character handle, or 0 if no record is available to this script.

## Notes

Requires an active game script VM and its owning program.

See also: IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead, RevivePerschar
