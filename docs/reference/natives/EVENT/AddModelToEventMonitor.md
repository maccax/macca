---
name: AddModelToEventMonitor
kind: native
category: EVENT
status: stable
confidence: verified
---

# AddModelToEventMonitor

Adds a model to the event monitor or updates its two flags.

```lua
AddModelToEventMonitor(modelId: Model, firstFlag: boolean, secondFlag: boolean): void
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).
- `firstFlag` (boolean): First monitor flag. What it does is not known yet.
- `secondFlag` (boolean): Second monitor flag. What it does is not known yet.

## Returns

No return value.

## Notes

Client only. The monitor holds up to 64 models. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddModelToEventMonitor('akane', true, true)
```
