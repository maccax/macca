---
name: UnlockIsNew
kind: native
category: UNLOCK
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UnlockIsNew(unlockHash))
```

See also: UnlockIsVisible, UnlockIsUnlocked, UnlockIsLootable
