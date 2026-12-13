---
name: UnlockIsUnlocked
kind: native
category: UNLOCK
status: experimental
confidence: verified
---

# UnlockIsUnlocked

Reads the unlocked state of a named unlock.

```lua
UnlockIsUnlocked(unlockHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `unlockHash` (Hash): Key identifying the unlock whose state is read. Observed literals include 0x35FBEA7B, 0x4746FC61, 0x01BAD7D5, 0xB8B5876A, 0x53FFAFBE.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the unlock exists and its unlocked flag is set.

## Notes

Client only.

See also: UnlockIsVisible, UnlockIsNew, UnlockIsLootable
