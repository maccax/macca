---
name: TriggerSonarBlip
kind: native
category: HUD
status: stable
confidence: strong
---

# TriggerSonarBlip

Triggers the sonar blip through the HUD.

```lua
TriggerSonarBlip(): void
```

## Returns

No return value.

## Notes

Client only. The signal takes no position or radius on this version. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TriggerSonarBlip()
```

See also: SetBlipScale, SetCamControlsMiniMapHeading
