---
name: IsThisModelAJetski
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsThisModelAJetski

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
