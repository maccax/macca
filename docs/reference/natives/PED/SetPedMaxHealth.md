---
name: SetPedMaxHealth
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMaxHealth

Sets the ped's maximum health.

```lua
SetPedMaxHealth(ped: Ped, healthPoints: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `healthPoints` (integer): Maximum health in whole health points.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetPedMaxHealth(PlayerPedId(), 0)
```

See also: SetHealthRechargeMultiplier, GetPedMaxHealth
