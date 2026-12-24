---
name: TryGetManagedValueByKey
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# TryGetManagedValueByKey

Looks up a managed value by key.

```lua
TryGetManagedValueByKey(recordKey: integer): (int64, boolean)
```

## Parameters

- `recordKey` (integer): Key used to look up the record. Signed 32-bit input. Its valid application range is unresolved.

## Returns

- `value` (int64): The value.
- `found` (boolean): True when the game found it.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local value, found = TryGetManagedValueByKey(0)
print(value, found)
```
