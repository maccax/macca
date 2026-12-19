---
name: UnlockIsVisible
kind: native
category: UNLOCK
status: stable
confidence: verified
---

# UnlockIsVisible

Reads the visibility flag of an unlock.

```lua
UnlockIsVisible(unlockHash: Hash, reserved: integer = 0): boolean
```

## Parameters

- `unlockHash` (Hash): Key identifying the unlock whose state is read. Observed literals include 0x9DEA54FB, 0x74113C00, vehiclepreset_dominatorbuggy_pv_preset1 (0xFBC312FD), vehiclepreset_elegy_pv_preset1 (0xFDC63D86), 0x58AA0CBE.
- `reserved` (integer): Compatibility argument. Pass 0, the value used for this lookup.

## Returns

True if the unlock exists and its visibility flag is set.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UnlockIsVisible(unlockHash))
```

See also: UnlockIsUnlocked, UnlockIsNew, UnlockIsLootable
