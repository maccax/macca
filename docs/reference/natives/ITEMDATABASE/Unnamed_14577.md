---
name: Unnamed_14577
kind: native
category: ITEMDATABASE
status: experimental
confidence: probable
---

# Unnamed_14577

Reads the first 32-bit value from an indexed 12-byte item entry. The index must be nonnegative and below the count.

```lua
Unnamed_14577(itemKey: Hash, index: integer, option: integer): integer
```

## Parameters

- `itemKey` (Hash): Key of the item definition to look up. 32-bit identifier for the lookup.
- `index` (integer): Zero-based item entry index. Negative values and indices greater than or equal to the count fail the lookup. Observed values (0).
- `option` (integer): Selects an option of the operation. Signed 32-bit input. Its valid application range is unresolved. Observed values (0).

## Returns

Signed 32-bit result.

Nobody knows its real name yet: `Unnamed_14577` is a placeholder. An idea? Open an issue.
