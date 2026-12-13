---
name: Unnamed_14448
kind: native
category: ITEMDATABASE
status: experimental
confidence: guess
---

# Unnamed_14448

Builds a result collection for the selected item key and reports whether the source record exists.

```lua
Unnamed_14448(itemKey: Hash, result: output buffer, selector: integer): boolean
```

## Parameters

- `itemKey` (Hash): Key of the item definition to look up. 32-bit identifier for the lookup. Observed values (0xFC62E076, 658337391).
- `result` (output buffer): Writable script-owned storage. A matching output binding is required.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved. Observed values (0).

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14448` is a placeholder. An idea? Open an issue.
