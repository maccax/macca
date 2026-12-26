---
name: DoesUnlockExist
kind: native
category: UNLOCK
status: experimental
confidence: strong
---

# DoesUnlockExist

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an unlock definition is recognised, even if still locked.

```lua
DoesUnlockExist(unlockHash: Hash, reserved: integer): boolean
```

## Parameters

- `unlockHash` (Hash): Unlock definition key.
- `reserved` (integer): Reserved, zero observed and ignored by the handler.

## Returns

Checks whether an unlock definition is recognised, even if still locked.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- unlockHash: unlock definition key
-- reserved: reserved, zero observed and ignored by the handler
print(DoesUnlockExist(unlockHash, reserved))
```
