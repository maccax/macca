---
name: Unnamed_13928
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_13928

Looks up a managed value and writes a separate success byte. The returned value and the flag belong to the same lookup.

```lua
Unnamed_13928(recordKey: integer, found: output buffer): int64
```

## Parameters

- `recordKey` (integer): Key used to look up the record. Signed 32-bit input. Its valid application range is unresolved.
- `found` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

64-bit result.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_13928` is a placeholder. An idea? Open an issue.
