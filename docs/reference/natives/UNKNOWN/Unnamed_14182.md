---
name: Unnamed_14182
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_14182

Finds a keyed entry and requests its value through the output buffer. The boolean indicates lookup success.

```lua
Unnamed_14182(recordId: integer, selector: uint32, value: output buffer): boolean
```

## Parameters

- `recordId` (integer): Identifier used to select the record. Signed 32-bit input. Its valid application range is unresolved.
- `selector` (uint32): Selects a member or operation within the current context. Unsigned integer input. Its valid application range is unresolved.
- `value` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14182` is a placeholder. An idea? Open an issue.
