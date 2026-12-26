---
name: UpdateScriptRecordGroupOptions
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# UpdateScriptRecordGroupOptions

Updates group options and reports whether the record was processed.

```lua
UpdateScriptRecordGroupOptions(groupId: integer, selector: integer, options: bytes[16]): boolean
```

## Parameters

- `groupId` (integer): Record group ID.
- `selector` (integer): Operation selector, exact meaning not confirmed yet.
- `options` (bytes[16]): 16-byte group values.

## Returns

Updates group options and reports whether the record was processed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: record group ID
-- selector: operation selector, exact meaning unconfirmed
-- options: 16-byte group values
print(UpdateScriptRecordGroupOptions(groupId, selector, options))
```
