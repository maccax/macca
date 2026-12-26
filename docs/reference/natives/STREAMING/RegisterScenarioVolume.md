---
name: RegisterScenarioVolume
kind: native
category: STREAMING
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterScenarioVolume(0, true)
```
