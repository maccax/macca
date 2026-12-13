---
name: Unnamed_14110
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_14110

Resolves a reference and runs a keyed operation. Some call sites pass the address of a local record.

```lua
Unnamed_14110(recordKey: integer, entity: Entity, option: boolean, data: script buffer): boolean
```

## Parameters

- `recordKey` (integer): Key used to look up the record. Signed 32-bit input. Its valid application range is unresolved.
- `entity` (Entity): World entity to resolve.
- `option` (boolean): Selects an option of the operation.
- `data` (script buffer): Script storage passed by reference. The access contract is unresolved.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14110` is a placeholder. An idea? Open an issue.
