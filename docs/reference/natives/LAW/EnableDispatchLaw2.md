---
name: EnableDispatchLaw2
kind: native
category: LAW
status: experimental
confidence: probable
---

# EnableDispatchLaw2

Changes a dispatch setting on the player’s law record. Its effect on responding units is unconfirmed.

```lua
EnableDispatchLaw2(playerPed: Ped, enabled: boolean): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

See also: SetCustomLawDispatchResponse, CreateLawDispatchResponseForCoords, ForceLawOnLocalPlayerImmediately
