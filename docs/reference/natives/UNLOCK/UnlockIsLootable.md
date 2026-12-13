---
name: UnlockIsLootable
kind: native
category: UNLOCK
status: experimental
confidence: verified
---

# UnlockIsLootable

Reads the lootable flag of an unlock.

```lua
UnlockIsLootable(unlockHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `unlockHash` (Hash): Key identifying the unlock whose state is read.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the unlock exists and has the lootable flag.

## Notes

Client only.

See also: UnlockIsNew, UnlockIsVisible, UnlockIsUnlocked
