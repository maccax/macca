---
name: GetDiscoverableNameHashFromModel
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetDiscoverableNameHashFromModel

Returns the name discovery key associated with the model, or zero if lookup fails.

```lua
GetDiscoverableNameHashFromModel(modelId: Model): Hash
```

## Parameters

- `modelId` (Model): Identifier accepted by the model registry.

## Returns

Signed 32-bit integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDiscoverableNameHashFromModel('akane'))
```
