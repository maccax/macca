---
name: GiveWeaponToPed
kind: function
category: WEAPON
status: stable
confidence: verified
---

# GiveWeaponToPed

Gives a weapon of the catalogue to a ped, within a few frames. Gifts follow one another.

```lua
GiveWeaponToPed(ped: Ped, weaponHash: Hash, ammo: integer?, isHidden: boolean?, equipNow: boolean?, components: Hash[]?): void
```

## Parameters

- `ped` (Ped): Ped to give the weapon to.
- `weaponHash` (Hash): Name or hash of the weapon, from GetModelCatalog("weapons"), for example weaponspec_pistol_polymer_default.
- `ammo` (integer?): Rounds added to those the ped has of this kind. Without a number: those the game gives with the weapon.
- `isHidden` (boolean?): No effect yet.
- `equipNow` (boolean?): true puts it in hand.
- `components` (Hash[]?): Names or hashes of the pieces the weapon comes with and keeps, 40 at most: GetWeaponComponents lists them. Each takes the place of the original one of the same slot, and the other slots keep theirs. A list with a piece of the slot frame, like that of a preset, or of the slot whole, is the whole weapon: nothing is added to it. Without a list: the original pieces.

## Returns

No return value.

## Notes

Client only. A failure is told on the console. The game lets a ped carry one one-handed weapon and two long ones: another one-handed weapon takes the place of the first, without an error, and HasPedGotWeapon becomes false for it. A ped who already has the weapon keeps theirs; with components, the new one takes its place, and the F8 console says how many the game left out because they belong to another weapon. A long weapon cannot be drawn in a vehicle.

## Example

```lua
GiveWeaponToPed(PlayerPedId(), 'weaponspec_pistol_polymer_default')
-- The same, dressed as a gang of the game carries it.
GiveWeaponToPed(PlayerPedId(), 'weaponspec_pistol_polymer_default', 60, false, true, GetWeaponPresetComponents('weaponpreset_pistol_polymer_ambient_cashcity_01'))
```

See also: GetModelCatalog, GetWeaponComponents, GetWeaponPresetComponents, RemoveWeaponFromPed, HasPedGotWeapon, SetCurrentPedWeapon
