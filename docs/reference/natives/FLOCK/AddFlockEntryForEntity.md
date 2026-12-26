---
name: AddFlockEntryForEntity
kind: native
category: FLOCK
status: experimental
confidence: strong
---

# AddFlockEntryForEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds a spatial entry tied to the entity to the flock and returns its ID, or -1 on failure.

```lua
AddFlockEntryForEntity(flockId: integer, entity: Entity, settingA: number, settingB: number, settingC: number, settingD: number, settingE: number, settingF: number, option: boolean): integer
```

## Parameters

- `flockId` (integer): Existing flock ID.
- `entity` (Entity): Dynamic entity used as a spatial reference.
- `settingA` (number): First request value, effect not confirmed yet.
- `settingB` (number): Second request value, effect not confirmed yet.
- `settingC` (number): Third request value, effect not confirmed yet.
- `settingD` (number): Fourth request value, effect not confirmed yet.
- `settingE` (number): Fifth request value, effect not confirmed yet.
- `settingF` (number): Sixth request value, effect not confirmed yet.
- `option` (boolean): Processing option, exact effect not confirmed yet.

## Returns

Adds a spatial entry tied to the entity to the flock and returns its ID, or -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- flockId: existing flock ID
print(AddFlockEntryForEntity(flockId, PlayerPedId(), 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, true))
```
