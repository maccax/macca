---
name: ResurrectPed
kind: native
category: PED
status: stable
confidence: strong
---

# ResurrectPed

Brings a dead ped back to life, where it lies. On the player, the red screen goes and the game no longer takes them elsewhere.

```lua
ResurrectPed(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Checked in game on 22/12/2026: two seconds after a death, the player stands up on the spot with full health and can walk. Without it, the game fades to black 6 seconds after a death and puts the player somewhere near. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
if IsEntityDead(PlayerPedId()) then ResurrectPed(PlayerPedId()) end
```

See also: IsEntityDead, TaskKnockedOut, EVENT_ENTITY_DESTROYED
