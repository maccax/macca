---
name: IsPersistentCharacterDead
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPersistentCharacterDead(perschar))
```

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, RevivePerschar
