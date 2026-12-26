---
name: ClearTimedPlayerFlag
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ClearTimedPlayerFlag

Clears a temporary player flag and cancels its expiration tracking.

```lua
ClearTimedPlayerFlag(key: uint32): void
```

## Parameters

- `key` (uint32): Key of the flag to clear.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearTimedPlayerFlag(0)
```
