---
name: ForceLawOnLocalPlayerImmediately
kind: native
category: LAW
status: stable
confidence: strong
---

# ForceLawOnLocalPlayerImmediately

Requests an immediate law response for the player. Returns a response identifier or -1 on failure.

```lua
ForceLawOnLocalPlayerImmediately(playerPed: Ped, lawKey: integer, responseKey: integer): integer
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `lawKey` (integer): Optional law response lookup key. Zero omits this lookup. Enumerated values are not confirmed yet.
- `responseKey` (integer): Optional law response lookup key. Zero omits this lookup. Enumerated values are not confirmed yet.

## Returns

Response identifier, or -1 on failure.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ForceLawOnLocalPlayerImmediately(PlayerPedId(), 0, 0))
```

See also: EnableDispatchLaw2, SetCustomLawDispatchResponse, CreateLawDispatchResponseForCoords
