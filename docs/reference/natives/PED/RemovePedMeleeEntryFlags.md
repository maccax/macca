---
name: RemovePedMeleeEntryFlags
kind: native
category: PED
status: stable
confidence: strong
---

# RemovePedMeleeEntryFlags

Removes options from a melee entry or the members of its associated group.

```lua
RemovePedMeleeEntryFlags(ped: Ped, meleeEntry: Hash, meleeOptions: uint32): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `meleeEntry` (Hash): Melee action or group key.
- `meleeOptions` (uint32): Option mask used when adding the entry.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedMeleeEntryFlags(PlayerPedId(), meleeEntry, 0)
```
