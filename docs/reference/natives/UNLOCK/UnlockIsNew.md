---
name: UnlockIsNew
kind: native
category: UNLOCK
status: experimental
confidence: verified
---

# UnlockIsNew

Reads the new-entry flag for an unlock.

```lua
UnlockIsNew(unlockHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `unlockHash` (Hash): Key identifying the unlock whose state is read. Observed literals include 0xFA6B2080.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the unlock exists and is marked new.

## Notes

Client only.

See also: UnlockIsVisible, UnlockIsUnlocked, UnlockIsLootable
