---
name: CuffPed
kind: native
category: TASK
status: stable
confidence: strong
---

# CuffPed

Applies the handcuffed state to the ped.

```lua
CuffPed(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
CuffPed(PlayerPedId())
```
