---
name: RemovePedFromHeadshotExecuteSlowcam
kind: native
category: CAM
status: stable
confidence: strong
---

# RemovePedFromHeadshotExecuteSlowcam

Removes the ped from the local player's headshot slow camera list.

```lua
RemovePedFromHeadshotExecuteSlowcam(ped: Ped): void
```

## Parameters

- `ped` (Ped): A ped in the world.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedFromHeadshotExecuteSlowcam(PlayerPedId())
```
