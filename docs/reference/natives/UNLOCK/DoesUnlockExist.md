---
name: DoesUnlockExist
kind: native
category: UNLOCK
status: stable
confidence: strong
---

# DoesUnlockExist

Checks whether an unlock definition is recognised, even if still locked.

```lua
DoesUnlockExist(unlockHash: Hash, reserved: integer): boolean
```

## Parameters

- `unlockHash` (Hash): Unlock definition key.
- `reserved` (integer): Reserved, zero observed and ignored by the handler.

## Returns

True if the unlock definition is recognized, even if the content remains locked.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesUnlockExist(unlockHash, 0))
```
