---
name: IsPlayerBeingArrested
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerBeingArrested

Checks the player ped's arrest state, optionally including the arrest task.

```lua
IsPlayerBeingArrested(playerPed: Ped, includeArrestTask: boolean): boolean
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `includeArrestTask` (boolean): true also checks for the ongoing arrest task. false reads the base arrest state. Observed values include true.

## Returns

true for an arrest state matched by the selected test.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
