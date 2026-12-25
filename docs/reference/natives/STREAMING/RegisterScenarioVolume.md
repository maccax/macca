---
name: RegisterScenarioVolume
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# RegisterScenarioVolume

Registers a volume with the scenario manager. The boolean selects the registration category.

```lua
RegisterScenarioVolume(volumeId: integer, category: boolean): void
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `category` (boolean): Category selector, exact effect on scenarios unknown.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
RegisterScenarioVolume(volumeId, true)
```
