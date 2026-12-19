---
name: IsPlayerActionAvailable
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerActionAvailable

Tests whether an action appears available. Strict mode requires activation. Both modes require an associated context.

```lua
IsPlayerActionAvailable(actionId: uint32, requireActive: boolean): boolean
```

## Parameters

- `actionId` (uint32): Identifier of the action being processed. Unsigned integer input. Its valid application range is unresolved.
- `requireActive` (boolean): Also requires an active action and additional context checks.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerActionAvailable(0, true))
```
