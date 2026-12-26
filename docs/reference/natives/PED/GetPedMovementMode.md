---
name: GetPedMovementMode
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedMovementMode

Reads the active movement mode. Returns zero if the component is missing.

```lua
GetPedMovementMode(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

The active movement mode, or 0 if the component is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedMovementMode(PlayerPedId()))
```
