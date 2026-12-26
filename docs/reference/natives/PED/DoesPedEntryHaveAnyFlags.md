---
name: DoesPedEntryHaveAnyFlags
kind: native
category: PED
status: experimental
confidence: probable
---

# DoesPedEntryHaveAnyFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether any requested flag is set for this ped and entry key.

```lua
DoesPedEntryHaveAnyFlags(ped: Ped, entryKey: uint32, flags: uint32): boolean
```

## Parameters

- `ped` (Ped): Live ped in the world.
- `entryKey` (uint32): Key of the entry to check.
- `flags` (uint32): 32-bit mask, zero returns false.

## Returns

Checks whether any requested flag is set for this ped and entry key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- entryKey: key of the entry to check
-- flags: 32-bit mask, zero returns false
print(DoesPedEntryHaveAnyFlags(PlayerPedId(), entryKey, flags))
```
