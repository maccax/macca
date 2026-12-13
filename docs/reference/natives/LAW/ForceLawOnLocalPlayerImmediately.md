---
name: ForceLawOnLocalPlayerImmediately
kind: native
category: LAW
status: experimental
confidence: probable
---

# ForceLawOnLocalPlayerImmediately

Requests an immediate law response for the player. Returns a response identifier or −1 on failure.

```lua
ForceLawOnLocalPlayerImmediately(playerPed: Ped, lawKey: integer, responseKey: integer): integer
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `lawKey` (integer): Optional law response lookup key. Zero omits this lookup. Enumerated values are unconfirmed.
- `responseKey` (integer): Optional law response lookup key. Zero omits this lookup. Enumerated values are unconfirmed.

## Returns

Response identifier, or −1 on failure.

See also: EnableDispatchLaw2, SetCustomLawDispatchResponse, CreateLawDispatchResponseForCoords
