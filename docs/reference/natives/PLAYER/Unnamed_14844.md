---
name: Unnamed_14844
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# Unnamed_14844

Copies text from a managed text object into an action entry when the selector is nonzero. The entry also retains the supplied flags.

```lua
Unnamed_14844(actionId: uint32, textObject: input buffer, selector: integer, flags: integer): void
```

## Parameters

- `actionId` (uint32): Identifier of the action being processed. Unsigned integer input. Its valid application range is unresolved.
- `textObject` (input buffer): Managed object whose text storage is resolved by the runtime. A Lua string cannot stand in for this object.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.
- `flags` (integer): Option bits passed to the operation. Their complete mapping is unresolved.

## Returns

No return value.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14844` is a placeholder. An idea? Open an issue.
