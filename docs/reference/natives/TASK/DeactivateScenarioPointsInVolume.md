---
name: DeactivateScenarioPointsInVolume
kind: native
category: TASK
status: stable
confidence: verified
---

# DeactivateScenarioPointsInVolume

Deactivates the scenario points inside a volume.

```lua
DeactivateScenarioPointsInVolume(volume: integer): void
```

## Parameters

- `volume` (integer): Integer handle identifying an existing volume.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(volume)
    DeactivateScenarioPointsInVolume(volume)
end
```

See also: GetScenarioPointTypePedIsUsing, DeactivateScenarioPointsInArea
