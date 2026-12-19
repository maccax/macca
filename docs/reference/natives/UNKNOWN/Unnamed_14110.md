---
name: Unnamed_14110
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# Unnamed_14110

Checks an entity against a key and an option. May supply a status code separate from the boolean result.

```lua
Unnamed_14110(recordKey: integer, entity: Entity, option: boolean): (boolean, bytes[8])
```

## Parameters

- `recordKey` (integer): Key used to look up the record. Signed 32-bit input. Its valid application range is unresolved.
- `entity` (Entity): World entity to resolve.
- `option` (boolean): Selects an option of the operation.

## Returns

- `result` (boolean): result
- `status` (bytes[8]): status

## Notes

Client only.

Nobody knows its real name yet: `Unnamed_14110` is a placeholder. An idea? Open an issue.
