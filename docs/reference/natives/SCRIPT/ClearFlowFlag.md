---
name: ClearFlowFlag
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ClearFlowFlag

Removes eligible registrations for a progress flag. The result indicates that the key was found. Some registrations may remain.

```lua
ClearFlowFlag(flagHash: Hash): boolean
```

## Parameters

- `flagHash` (Hash): Key of the progress flag to clear.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.
