---
name: UnlockIsUnlocked
kind: native
category: UNLOCK
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UnlockIsUnlocked(unlockHash))
```

See also: UnlockIsVisible, UnlockIsNew, UnlockIsLootable
