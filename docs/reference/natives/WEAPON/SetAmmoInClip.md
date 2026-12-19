---
name: SetAmmoInClip
kind: native
category: WEAPON
status: stable
confidence: verified
---

# SetAmmoInClip

Requests a clip count for a particular inventory weapon.

```lua
SetAmmoInClip(ped: Ped, guid: bytes[16], rounds: integer): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (bytes[16]): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
- `rounds` (integer): Requested number of rounds in the clip. Use a nonnegative count. Capacity and available ammunition can limit it.

## Returns

True when the update succeeds. Read the clip again for the applied count.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetAmmoInClip(PlayerPedId(), guid, 0))
```

See also: GetMaxAmmo, GetMaxAmmoInClip, GetAmmoInClipByInventoryUid
