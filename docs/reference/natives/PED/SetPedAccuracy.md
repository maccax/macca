---
name: SetPedAccuracy
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedAccuracy

Sets the ped's shooting accuracy.

```lua
SetPedAccuracy(ped: Ped, accuracy: uint32): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `accuracy` (uint32): Shooting accuracy as an integer from 0 to 100.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetPedAccuracy(PlayerPedId(), 50)
```

See also: GetPedAccuracy
