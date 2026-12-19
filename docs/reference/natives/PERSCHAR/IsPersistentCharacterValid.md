---
name: IsPersistentCharacterValid
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPersistentCharacterValid(perschar))
```

See also: CreatePersistentCharacter, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead, RevivePerschar
