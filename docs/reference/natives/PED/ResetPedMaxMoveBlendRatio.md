---
name: ResetPedMaxMoveBlendRatio
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPedMaxMoveBlendRatio

Removes the maximum pace set by SetPedMaxMoveBlendRatio: the ped moves at the pace of its tasks again.

```lua
ResetPedMaxMoveBlendRatio(ped: Ped): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the player or on a ped created by a script, the other players see the change too. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetPedMaxMoveBlendRatio(PlayerPedId(), 1.0)
Wait(5000)
ResetPedMaxMoveBlendRatio(PlayerPedId())
```

See also: SetPedMaxMoveBlendRatio, ResetPedMinMoveBlendRatio
