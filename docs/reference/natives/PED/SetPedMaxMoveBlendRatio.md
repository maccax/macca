---
name: SetPedMaxMoveBlendRatio
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedMaxMoveBlendRatio

Sets the fastest pace a ped may take, whatever its tasks ask. It stays until ResetPedMaxMoveBlendRatio.

```lua
SetPedMaxMoveBlendRatio(ped: Ped, ratio: number): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `ratio` (number): Fastest pace allowed, from 0.0 to 3.0 (no limit). Measured on a man of the street: 0.5 gives 1.1 metres per second, 1.0 1.8 (a walk), 1.5 2.3, 2.0 5.7 (a run), 2.5 6.4 and 3.0 7.1. A ped that already runs takes about two seconds to slow down.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Once is enough: no need to call it every frame. On the player or on a ped created by a script, the other players see it too; such a ped keeps it when another player takes it over. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetPedMaxMoveBlendRatio(PlayerPedId(), 1.0)
```

See also: ResetPedMaxMoveBlendRatio, SetPedMinMoveBlendRatio, SetPedDesiredLocoMotionType
