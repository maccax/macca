---
name: TryGetManagedValueByKey
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# TryGetManagedValueByKey

Looks up a managed value and writes a separate success byte. The returned value and the flag belong to the same lookup.

```lua
TryGetManagedValueByKey(recordKey: integer): (int64, boolean)
```

## Parameters

- `recordKey` (integer): Key used to look up the record. Signed 32-bit input. Its valid application range is unresolved.

## Returns

- `result` (int64): result
- `found` (boolean): found

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, found = TryGetManagedValueByKey(0)
print(result, found)
```
