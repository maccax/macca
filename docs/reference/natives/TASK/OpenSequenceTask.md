---
name: OpenSequenceTask
kind: native
category: TASK
status: experimental
confidence: guess
---

# OpenSequenceTask

Begins recording a sequence and writes its ID to the supplied output.

```lua
OpenSequenceTask(sequenceOut: out<integer>): void
```

## Parameters

- `sequenceOut` (out<integer>): Writable 32-bit output for the new sequence ID.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The function returns no value. The new ID is written into a writable 32-bit variable.

## Example

```lua
-- OpenSequenceTask requires a typed binding for reference arguments.
```
