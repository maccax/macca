---
name: SetTimedPlayerFlag
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# SetTimedPlayerFlag

Sets or renews a timed flag for the local player. The duration and options determine when it expires.

```lua
SetTimedPlayerFlag(key: uint32, duration: integer, flags: uint32): void
```

## Parameters

- `key` (uint32): Temporary flag key.
- `duration` (integer): Delay added to the game timer, 16000 observed.
- `flags` (uint32): Early removal mask. Value 1 checks the player ped and value 8 checks how far it has moved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTimedPlayerFlag(0, 0, 0)
```
