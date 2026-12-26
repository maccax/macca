---
name: AttachAlternatePlayerActionCode
kind: native
category: PLAYER
status: stable
confidence: strong
---

# AttachAlternatePlayerActionCode

Attaches a nonzero key to a player action in a fixed mode.

```lua
AttachAlternatePlayerActionCode(actionId: integer, actionKey: Hash): void
```

## Parameters

- `actionId` (integer): Existing action identifier.
- `actionKey` (Hash): 32-bit key. The complete list is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AttachAlternatePlayerActionCode(0, actionKey)
```

See also: GetPlayerPed
