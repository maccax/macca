---
name: Unnamed_14575
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# Unnamed_14575

Uses the companion keyed audio lookup and reports whether the requested output was found.

```lua
Unnamed_14575(groupKey: integer, entryKey: integer, result: output buffer): boolean
```

## Parameters

- `groupKey` (integer): Lookup key of the group. Signed 32-bit input. Its valid application range is unresolved.
- `entryKey` (integer): Lookup key of the entry. Signed 32-bit input. Its valid application range is unresolved.
- `result` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14575` is a placeholder. An idea? Open an issue.
