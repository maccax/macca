---
name: AddPedMeleeEntryFlags
kind: native
category: PED
status: stable
confidence: strong
---

# AddPedMeleeEntryFlags

Adds options to a melee entry or to the members of a group. A zero key is ignored.

```lua
AddPedMeleeEntryFlags(ped: Ped, meleeEntry: Hash, meleeOptions: uint32): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `meleeEntry` (Hash): Nonzero key of an entry or group in the melee registry.
- `meleeOptions` (uint32): Options limited to masks 1, 2, 8 and 16. Mask 4 is added.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPedMeleeEntryFlags(PlayerPedId(), meleeEntry, 0)
```
