---
name: RevivePerschar
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# RevivePerschar

Requests revival of a persistent character and reports the result.

```lua
RevivePerschar(perschar: Perschar): boolean
```

## Parameters

- `perschar` (Perschar): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

Whether the requested change was accepted.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RevivePerschar(perschar))
```

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceSpawnPerschar, ForceDespawnPerschar, IsPersistentCharacterDead
