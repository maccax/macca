---
name: GetAwardEntryCodeAtIndex
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# GetAwardEntryCodeAtIndex

Reads the code at the start of an award entry. Returns zero if the record or index is missing.

```lua
GetAwardEntryCodeAtIndex(awardKey: Hash, index: integer, option: integer = 0): integer
```

## Parameters

- `awardKey` (Hash): Award definition key.
- `index` (integer): Zero-based item entry index. Negative values and indices greater than or equal to the count fail the lookup.
- `option` (integer): Selects an option of the operation. Signed 32-bit input. Its valid application range is unresolved.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAwardEntryCodeAtIndex(awardKey, 0, 0))
```
