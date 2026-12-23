---
name: UnlockSetNew
kind: native
category: UNLOCK
status: stable
confidence: verified
---

# UnlockSetNew

Marks an unlock entry as new or clears that mark if the initial check succeeds.

```lua
UnlockSetNew(unlockHash: Hash, isNew: boolean, reserved: integer = 0): void
```

## Parameters

- `unlockHash` (Hash): Unlock entry key.
- `isNew` (boolean): Marks the entry as new when true.
- `reserved` (integer): Slot read and then replaced by an internal setting, zero in all observed calls.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnlockSetNew(unlockHash, true, 0)
```
