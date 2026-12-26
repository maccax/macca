---
name: GetAwardEntryCount
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# GetAwardEntryCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts entries in an award. A missing record returns zero.

```lua
GetAwardEntryCount(awardKey: Hash, option: integer): integer
```

## Parameters

- `awardKey` (Hash): Award key.
- `option` (integer): Lookup selector, 0 observed.

## Returns

Counts entries in an award. A missing record returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- awardKey: award key
-- option: lookup selector, 0 observed
print(GetAwardEntryCount(awardKey, option))
```
