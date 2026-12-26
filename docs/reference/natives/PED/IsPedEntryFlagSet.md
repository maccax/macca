---
name: IsPedEntryFlagSet
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedEntryFlagSet

Looks up an entry by code and tests the specified bit of its flag set for the character.

```lua
IsPedEntryFlagSet(ped: Ped, entryCode: uint32, bitIndex: uint32): boolean
```

## Parameters

- `ped` (Ped): Live ped in the world.
- `entryCode` (uint32): Key of the entry to check.
- `bitIndex` (uint32): Position from 0 to 31 in the first word.

## Returns

True if the specified bit is set in the ped's entry for that code.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedEntryFlagSet(PlayerPedId(), 0, 0))
```
