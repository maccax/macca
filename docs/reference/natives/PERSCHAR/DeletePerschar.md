---
name: DeletePerschar
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# DeletePerschar

Releases ownership of a persistent character if its owner is still valid. The record may remain after the call.

```lua
DeletePerschar(perschar: Perschar): void
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DeletePerschar(perschar)
```

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead
