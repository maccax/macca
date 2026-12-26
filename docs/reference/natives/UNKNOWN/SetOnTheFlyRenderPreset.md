---
name: SetOnTheFlyRenderPreset
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# SetOnTheFlyRenderPreset

Selects an on-demand rendering preset. A switch can be rejected while renders are queued.

```lua
SetOnTheFlyRenderPreset(presetHash: Hash): boolean
```

## Parameters

- `presetHash` (Hash): On-demand render preset hash.

## Returns

True if the rendering preset selection was accepted.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetOnTheFlyRenderPreset(presetHash))
```
