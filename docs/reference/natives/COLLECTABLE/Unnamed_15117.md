---
name: Unnamed_15117
kind: native
category: COLLECTABLE
status: experimental
confidence: guess
---

# Unnamed_15117

Looks up collectible data using two selectors and an output buffer.

```lua
Unnamed_15117(category: integer, item: integer, record: output buffer): boolean
```

## Parameters

- `category` (integer): Selects the record category. Signed 32-bit input. Its valid application range is unresolved.
- `item` (integer): Signed 32-bit input. Its valid application range is unresolved.
- `record` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_15117` is a placeholder. An idea? Open an issue.
