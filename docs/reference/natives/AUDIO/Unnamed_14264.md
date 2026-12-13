---
name: Unnamed_14264
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# Unnamed_14264

Adds a resolved entry to one of four lists on the subject. An occupied or unavailable slot can reject the entry. The audio role of the lists is provisional.

```lua
Unnamed_14264(subject: bytes[16], entry: managed object, slot: uint32): void
```

## Parameters

- `subject` (bytes[16]): 16-byte subject reference resolved by the service.
- `entry` (managed object): Live entry to append to the selected list.
- `slot` (uint32): Destination slot, 0 through 3 inclusive.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14264` is a placeholder. An idea? Open an issue.
