---
name: RequestObjectCreation
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# RequestObjectCreation

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues object creation and returns a request handle.

```lua
RequestObjectCreation(modelId: Model, placement: bytes[16], firstOption: boolean, secondOption: boolean, thirdOption: boolean, mode: integer, context: int64, taskToken: uint32): int64
```

## Parameters

- `modelId` (Model): Loaded object model ID.
- `placement` (bytes[16]): 16-byte object placement block.
- `firstOption` (boolean): First creation option.
- `secondOption` (boolean): Second creation option.
- `thirdOption` (boolean): Additional creation option.
- `mode` (integer): Processing mode, exact meaning not confirmed yet.
- `context` (int64): Valid asynchronous task context.
- `taskToken` (uint32): Task callback token.

## Returns

Queues object creation and returns a request handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- placement: 16-byte object placement block
-- mode: processing mode, exact meaning unconfirmed
-- context: valid asynchronous task context
-- taskToken: task callback token
print(RequestObjectCreation('akane', placement, true, true, true, mode, context, taskToken))
```
