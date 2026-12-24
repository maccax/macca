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
- `profileHash` (Hash): The armour, by its name or its hash: "STANDARD_PLAYER_ARMOUR", the usual one, or "LIGHT_ARMOUR". The game has no other.

## Returns

No return value.

## Notes

Client only. A model or outfit without usable armour zones can keep zero armour.

## Example

```lua
SetArmourProfile(PlayerPedId(), 'STANDARD_PLAYER_ARMOUR')
```

See also: SetArmourZoneHealth, GetPedTotalArmour
