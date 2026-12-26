---
name: IsThisModelAJetski
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsThisModelAJetski

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the model is a personal watercraft.

```lua
IsThisModelAJetski(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Vehicle model ID.

## Returns

Checks whether the model is a personal watercraft.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsThisModelAJetski('akane'))
```
