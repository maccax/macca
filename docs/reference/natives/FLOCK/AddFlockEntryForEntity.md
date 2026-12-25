---
name: AddFlockEntryForEntity
kind: native
category: FLOCK
status: experimental
confidence: strong
---

# AddFlockEntryForEntity

Adds a spatial entry tied to the entity to the flock and returns its ID, or -1 on failure.

```lua
AddFlockEntryForEntity(flockId: integer, entity: Entity, settingA: number, settingB: number, settingC: number, settingD: number, settingE: number, settingF: number, option: boolean): integer
```

## Parameters

- `flockId` (integer): Existing flock ID.
- `entity` (Entity): Dynamic entity used as a spatial reference.
- `settingA` (number): First request value, effect unconfirmed.
- `settingB` (number): Second request value, effect unconfirmed.
- `settingC` (number): Third request value, effect unconfirmed.
- `settingD` (number): Fourth request value, effect unconfirmed.
- `settingE` (number): Fifth request value, effect unconfirmed.
- `settingF` (number): Sixth request value, effect unconfirmed.
- `option` (boolean): Processing option, exact effect unconfirmed.

## Returns

Adds a spatial entry tied to the entity to the flock and returns its ID, or -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- flockId: existing flock ID
print(AddFlockEntryForEntity(flockId, PlayerPedId(), 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, true))
```
