---
name: Unnamed_15070
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# Unnamed_15070

Copies ten bytes into one of the two settings slots in a record group.

```lua
Unnamed_15070(groupId: integer, selector: integer, options: bytes[16]): boolean
```

## Parameters

- `groupId` (integer): A valid existing group identifier is required.
- `selector` (integer): Slot zero or one.
- `options` (bytes[16]): Eight data bytes followed by two option bytes.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only.

Nobody knows its real name yet: `Unnamed_15070` is a placeholder. An idea? Open an issue.
