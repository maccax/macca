---
name: Unnamed_15011
kind: native
category: COLLECTABLE
status: experimental
confidence: guess
---

# Unnamed_15011

Looks up a collectible record using three selectors and reports whether a provider supplied data.

```lua
Unnamed_15011(category: integer, item: integer, selector: integer, record: output buffer): boolean
```

## Parameters

- `category` (integer): Selects the record category. Signed 32-bit input. Its valid application range is unresolved.
- `item` (integer): Signed 32-bit input. Its valid application range is unresolved.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.
- `record` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_15011` is a placeholder. An idea? Open an issue.
