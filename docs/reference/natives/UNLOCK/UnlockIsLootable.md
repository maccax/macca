---
name: UnlockIsLootable
kind: native
category: UNLOCK
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UnlockIsLootable(unlockHash))
```

See also: UnlockIsNew, UnlockIsVisible, UnlockIsUnlocked
