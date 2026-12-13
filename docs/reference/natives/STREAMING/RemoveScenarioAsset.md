---
name: RemoveScenarioAsset
kind: native
category: STREAMING
status: experimental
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

Client only.
