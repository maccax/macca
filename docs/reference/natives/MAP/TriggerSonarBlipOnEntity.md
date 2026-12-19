---
name: TriggerSonarBlipOnEntity
kind: native
category: MAP
status: stable
confidence: probable
---

# TriggerSonarBlipOnEntity

Requests a sonar marker for an entity. A visible effect remains unconfirmed.

```lua
TriggerSonarBlipOnEntity(entity: Entity): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TriggerSonarBlipOnEntity(PlayerPedId())
```
