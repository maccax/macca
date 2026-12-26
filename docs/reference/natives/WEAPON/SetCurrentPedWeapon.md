---
name: SetCurrentPedWeapon
kind: native
category: WEAPON
status: stable
confidence: verified
---

# SetCurrentPedWeapon

Equips a weapon from the ped's inventory.

```lua
SetCurrentPedWeapon(ped: Ped, weaponHash: Hash, equipNow: boolean = true): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `weaponHash` (Hash): Weapon definition name or 32-bit hash from the weapons catalogue.
- `equipNow` (boolean): true requests immediate equipping. The weapon must be owned. Default is true.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetCurrentPedWeapon(PlayerPedId(), GetPedCurrentHeldWeapon(PlayerPedId()))
```

See also: GetPedCurrentHeldWeapon, HasPedGotWeapon
