---
name: GetAwardEntryCount
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# GetAwardEntryCount

Counts entries in an award. A missing record returns zero.

```lua
GetAwardEntryCount(awardKey: Hash, option: integer): integer
```

## Parameters

- `awardKey` (Hash): Award key.
- `option` (integer): Lookup selector, 0 observed.

## Returns

The award's entry count, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAwardEntryCount(awardKey, 0))
```
