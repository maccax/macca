---
name: SetTimedPlayerFlag
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetTimedPlayerFlag

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- key: temporary flag key
-- duration: delay added to the game timer, 16000 observed
-- flags: early removal mask
SetTimedPlayerFlag(key, duration, flags)
```
