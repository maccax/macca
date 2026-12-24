---
name: GetPedHasInteractedWithPlayer
kind: native
category: PED
status: stable
confidence: verified
---

# GetPedHasInteractedWithPlayer

Checks for a recorded interaction with this player more recent than the specified window.

```lua
GetPedHasInteractedWithPlayer(ped: Ped, player: uint32, interactionId: integer, windowMs: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `player` (uint32): Local player index returned by GetPlayerIndex().
- `interactionId` (integer): Interaction category recorded for this player and ped. Names for the numeric categories remain unconfirmed. Observed examples include 4, 5, 7, 10, 11, 26, 31, 45, 48, 54, 59, 80, 82, 92, 94, 96, 99, 108.
- `windowMs` (uint32): Look-back interval in milliseconds. Observed values include 500, 600, 1000, 2000, 5000, 10000, 15000, 30000.

## Returns

true if this ped has a matching interaction with this player whose age is less than windowMs.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedHasInteractedWithPlayer(PlayerPedId(), PlayerId(), 4, 0))
```

See also: GetPedHasSimplePlayerMemoryChanged, PedSetSimplePlayerMemory
