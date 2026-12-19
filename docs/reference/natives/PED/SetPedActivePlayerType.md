---
name: SetPedActivePlayerType
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedActivePlayerType

Sets the ped's active-player classification.

```lua
SetPedActivePlayerType(ped: Ped, playerType: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `playerType` (integer): Active-player type selector.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedActivePlayerType(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
