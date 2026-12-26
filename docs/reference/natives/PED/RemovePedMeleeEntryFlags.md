---
name: RemovePedMeleeEntryFlags
kind: native
category: PED
status: experimental
confidence: strong
---

# RemovePedMeleeEntryFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- meleeEntry: melee action or group key
-- meleeOptions: option mask used when adding the entry
RemovePedMeleeEntryFlags(PlayerPedId(), meleeEntry, meleeOptions)
```
