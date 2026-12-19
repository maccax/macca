---
name: ResetPlayerArrestState
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ResetPlayerArrestState

Resets the player ped's arrest state.

```lua
ResetPlayerArrestState(playerPed: Ped): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPlayerArrestState(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
