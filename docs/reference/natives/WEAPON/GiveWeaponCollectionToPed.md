---
name: GiveWeaponCollectionToPed
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GiveWeaponCollectionToPed

Requests an equipment collection for the character's inventory.

```lua
GiveWeaponCollectionToPed(ped: Ped, collectionHash: Hash, loadoutHash: Hash): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `collectionHash` (Hash): Equipment collection selector. Observed values are 0, LOADOUT_DEFAULT (0xAFEF2A99) and PISTOL_CHANCE_FOR_KNIFE (0x9311DED4). Zero selects the default collection identifier on the inventory path.
- `loadoutHash` (Hash): Inventory context accompanying the collection. Use the name loadout (107295453). Other contexts are unverified.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
GiveWeaponCollectionToPed(PlayerPedId(), collectionHash, loadoutHash)
```

See also: HasPedGotWeapon, IsPedCarryingWeapon
