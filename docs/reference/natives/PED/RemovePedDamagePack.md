---
name: RemovePedDamagePack
kind: native
category: PED
status: stable
confidence: strong
---

# RemovePedDamagePack

Removes a selected damage pack from the ped directly or through a transition.

```lua
RemovePedDamagePack(ped: Ped, damagePackKey: Hash, fadePack: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `damagePackKey` (Hash): Hash of the damage pack applied to the ped.
- `fadePack` (boolean): True starts the pack transition, false removes entries directly.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedDamagePack(PlayerPedId(), damagePackKey, true)
```
