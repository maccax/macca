---
name: ClearSequenceTask
kind: native
category: TASK
status: experimental
confidence: guess
---

# ClearSequenceTask

Releases a sequence and clears the caller’s sequence ID.

```lua
ClearSequenceTask(sequenceRef: inout<integer>): void
```

## Parameters

- `sequenceRef` (inout<integer>): Writable variable containing a sequence ID. The call can clear it.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The caller’s writable sequence ID becomes zero.

## Example

```lua
-- ClearSequenceTask requires a typed binding for reference arguments.
```
