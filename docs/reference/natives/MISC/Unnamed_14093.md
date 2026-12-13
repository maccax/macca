---
name: Unnamed_14093
kind: native
category: MISC
status: experimental
confidence: guess
---

# Unnamed_14093

Converts a managed descriptor into an entry, appends it to the selected record and signals the change. Returns whether the entry was added.

```lua
Unnamed_14093(recordId: integer, descriptor: managed reference): boolean
```

## Parameters

- `recordId` (integer): Identifier used to find the record.
- `descriptor` (managed reference): A valid managed object of the expected class. A raw number or byte buffer cannot supply this object.

## Returns

Boolean. Returns whether the entry was added.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14093` is a placeholder. An idea? Open an issue.
