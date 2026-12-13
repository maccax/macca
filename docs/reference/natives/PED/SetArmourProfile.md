---
name: SetArmourProfile
kind: native
category: PED
status: stable
confidence: verified
---

# SetArmourProfile

Assigns an armour profile to the ped.

```lua
SetArmourProfile(ped: Ped, profileHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `profileHash` (Hash): Armour profile name or hash, for example "standard_player_armour".

## Returns

No return value.

## Notes

Client only. A model or outfit without usable armour zones can keep zero armour.

## Example

```lua
SetArmourProfile(PlayerPedId(), "standard_player_armour")
```

See also: SetArmourZoneHealth, GetPedTotalArmour
