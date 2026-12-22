---
name: AddPedMeleeEntryFlags
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
AddPedMeleeEntryFlags(ped, meleeEntry, meleeOptions)
```
