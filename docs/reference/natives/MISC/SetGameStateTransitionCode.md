---
name: SetGameStateTransitionCode
kind: native
category: MISC
status: stable
confidence: verified
---

# SetGameStateTransitionCode

Stores a transition code. Zero, one and two occur before resuming play, death and arrest respectively. The effect of other codes is unknown.

```lua
SetGameStateTransitionCode(stateCode: integer): void
```

## Parameters

- `stateCode` (integer): Code selecting a state. The full mapping is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGameStateTransitionCode(0)
```
