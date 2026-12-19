---
name: SetPlayerCharacterSelectionValue
kind: native
category: PLAYER
status: stable
confidence: probable
---

# SetPlayerCharacterSelectionValue

Stores a value associated with player character selection. Its meaning is uncertain.

```lua
SetPlayerCharacterSelectionValue(value: integer): void
```

## Parameters

- `value` (integer): 32-bit selection value. Zero has been observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerCharacterSelectionValue(0)
```

See also: GetPlayerIndex
