---
name: GiveWeaponCollectionToPed
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GiveWeaponCollectionToPed

Gives a ped one of the loadouts of the game: its weapons, with their pieces and their ammunition.

```lua
GiveWeaponCollectionToPed(ped: Ped, collectionHash: Hash, loadoutHash: Hash): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `collectionHash` (Hash): The loadout: [weapon-loadouts.md](../../weapon-loadouts.md) has the list and what each one gives, for example "LO_AMBIENT_AGGRESSIVE".
- `loadoutHash` (Hash): Always "loadout".

## Returns

No return value.

## Notes

Client only. 532 loadouts tried in game on 24/12/2026, each gives the weapon it says. Some draw one weapon among several: call it again on another ped, it may get another one.

## Example

```lua
GiveWeaponCollectionToPed(PlayerPedId(), 'LO_AMBIENT_AGGRESSIVE', 'loadout')
```

See also: GiveWeaponToPed, GetCurrentPedWeapon, RemoveAllPedWeapons
