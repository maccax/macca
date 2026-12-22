---
name: RemoveModelFromEventMonitor
kind: native
category: ENTITY
status: stable
confidence: verified
---

# RemoveModelFromEventMonitor

Removes a model from the event monitor's model list.

```lua
RemoveModelFromEventMonitor(modelId: Model): void
```

## Parameters

- `modelId` (Model): Associated model identifier.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveModelFromEventMonitor('akane')
```
