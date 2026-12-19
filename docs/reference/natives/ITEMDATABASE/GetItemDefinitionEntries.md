---
name: GetItemDefinitionEntries
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# GetItemDefinitionEntries

Builds a result collection for the selected item key and reports whether the source record exists.

```lua
GetItemDefinitionEntries(itemKey: Hash, result: int64, selector: integer): (boolean, int64)
```

## Parameters

- `itemKey` (Hash): Key of the item definition to look up. 32-bit identifier for the lookup.
- `result` (int64): Initialized managed array reference that may be replaced.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.

## Returns

- `result` (boolean): result
- `result` (int64): result

## Notes

Client only. Closed: it needs an object that the game manages itself, which a script cannot make. A number in its place stops the game.

## Example

```lua
local result, result = GetItemDefinitionEntries(itemKey, 0, 0)
print(result, result)
```
