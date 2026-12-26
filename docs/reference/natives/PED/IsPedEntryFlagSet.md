---
name: IsPedEntryFlagSet
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedEntryFlagSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up an entry by code and tests the specified bit of its flag set for the character.

```lua
IsPedEntryFlagSet(ped: Ped, entryCode: uint32, bitIndex: uint32): boolean
```

## Parameters

- `ped` (Ped): Live ped in the world.
- `entryCode` (uint32): Key of the entry to check.
- `bitIndex` (uint32): Position from 0 to 31 in the first word.

## Returns

Looks up an entry by code and tests the specified bit of its flag set for the character.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- entryCode: key of the entry to check
-- bitIndex: position from 0 to 31 in the first word
print(IsPedEntryFlagSet(PlayerPedId(), entryCode, bitIndex))
```
