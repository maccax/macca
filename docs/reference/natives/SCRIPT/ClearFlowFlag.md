---
name: ClearFlowFlag
kind: native
category: SCRIPT
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ClearFlowFlag(flagHash))
```
