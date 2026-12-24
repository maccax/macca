---
name: RemoveScenarioAsset
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RemoveScenarioAsset

Releases a scenario streaming asset and returns the release flag.

```lua
RemoveScenarioAsset(scenarioHash: Hash): boolean
```

## Parameters

- `scenarioHash` (Hash): Name key of a scenario streaming asset.

## Returns

True when the engine accepts the operation, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RemoveScenarioAsset('DPS_Lean_Wall_OnLeft'))
```
