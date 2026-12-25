---
name: ClearTimedPlayerFlag
kind: native
category: SCRIPT
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- key: key of the flag to clear
ClearTimedPlayerFlag(key)
```
