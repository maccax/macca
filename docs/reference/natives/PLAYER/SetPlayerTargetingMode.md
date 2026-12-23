---
name: SetPlayerTargetingMode
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetPlayerTargetingMode

Selects a player targeting mode.

```lua
SetPlayerTargetingMode(targetMode: integer, targetOption: boolean = false): void
```

## Parameters

- `targetMode` (integer): Targeting mode identifier.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerTargetingMode(0, true)
```
