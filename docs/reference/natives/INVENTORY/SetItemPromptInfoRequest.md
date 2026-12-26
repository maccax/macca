---
name: SetItemPromptInfoRequest
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# SetItemPromptInfoRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits item prompt information for a world entity.

```lua
SetItemPromptInfoRequest(entity: Entity, promptRequest: in<PromptRequest>): void
```

## Parameters

- `entity` (Entity): Live world entity whose item prompt is being updated.
- `promptRequest` (in<PromptRequest>): Structured prompt request with a priority and managed references. Higher or equal priority can replace the current request.

## Returns

No return value.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- SetItemPromptInfoRequest requires a typed game binding.
-- No return value.
```
