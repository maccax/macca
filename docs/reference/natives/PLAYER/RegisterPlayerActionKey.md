---
name: RegisterPlayerActionKey
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RegisterPlayerActionKey

Registers a key with the player action manager after checking for an existing entry.

```lua
RegisterPlayerActionKey(actionKey: int64): void
```

## Parameters

- `actionKey` (int64): 64-bit key in the player action registry.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterPlayerActionKey(0)
```

See also: ChangePlayerToPed
