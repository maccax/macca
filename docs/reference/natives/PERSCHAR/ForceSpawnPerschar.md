---
name: ForceSpawnPerschar
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# ForceSpawnPerschar

Requests the persistent character's world ped. The result can be empty while spawning.

```lua
ForceSpawnPerschar(perschar: Entity): Ped
```

## Parameters

- `perschar` (Entity): Persistent-character record, obtained by looking up a character definition or converting a ped.

## Returns

Handle of the world ped if already available, otherwise 0. The spawn request can still be pending.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ForceSpawnPerschar(PlayerPedId()))
```

See also: CreatePersistentCharacter, IsPersistentCharacterValid, ForceDespawnPerschar, IsPersistentCharacterDead, RevivePerschar
