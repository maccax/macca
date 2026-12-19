---
name: ForceDespawnPerschar
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ForceDespawnPerschar(perschar)
```

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, IsPersistentCharacterDead, RevivePerschar
