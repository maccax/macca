---
name: DoesPedMatchRequest
kind: native
category: PED
status: stable
confidence: strong
---

# DoesPedMatchRequest

Tests the ped against an identifier. A low 16-bit value of 65535 fails the test.

```lua
DoesPedMatchRequest(ped: Ped, requestId: integer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `requestId` (integer): Request token whose low sixteen bits must differ from 65535.

## Returns

Boolean. Tests the ped against an identifier.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPedMatchRequest(PlayerPedId(), 0))
```
