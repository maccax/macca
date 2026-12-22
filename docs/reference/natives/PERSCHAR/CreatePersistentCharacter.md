---
name: CreatePersistentCharacter
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# CreatePersistentCharacter

Obtains a persistent-character record from its definition for the calling script.

```lua
CreatePersistentCharacter(characterHash: Hash): Perschar
```

## Parameters

- `characterHash` (Hash): Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record. Observed values include 0x072B3FF4 (a main character) and 0xECDE033B.

## Returns

Persistent-character handle, or 0 if no record is available to this script.

## Notes

Client only. Requires an active game script VM and its owning program. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreatePersistentCharacter(characterHash))
```

See also: IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead, RevivePerschar
