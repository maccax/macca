---
name: ShootSingleBulletBetweenCoordsIgnoreEntity
kind: native
category: MISC
status: experimental
confidence: guess
---

# ShootSingleBulletBetweenCoordsIgnoreEntity

Requests a simulated shot between two points with an entity exclusion.

```lua
ShootSingleBulletBetweenCoordsIgnoreEntity(start: vector3, destination: vector3, damage: integer, shotOption: boolean, weaponHash: Hash, owner: Entity, audible: boolean, speed: number, shotFlag: boolean, ignoreEntity: Entity, exclusionData: string): void
```

## Parameters

- `start` (vector3): Starting point in world coordinates.
- `destination` (vector3): Endpoint in world coordinates.
- `damage` (integer): Simulated damage magnitude associated with the shot.
- `shotOption` (boolean): Additional simulated shot switch. Its effect is unresolved.
- `weaponHash` (Hash): 32-bit key selecting the simulated projectile or weapon type.
- `owner` (Entity): World entity credited with the simulated shot.
- `audible` (boolean): Candidate switch for audible projectile effects.
- `speed` (number): Simulated projectile speed. Its physical unit and accepted bounds are unconfirmed.
- `shotFlag` (boolean): Additional simulated shot switch. Its effect is unresolved.
- `ignoreEntity` (Entity): Entity reference to exclude from the query or simulation, subject to confirmation for this variant.
- `exclusionData` (string): Sixteen bytes copied as one argument. Field meanings and the accepted layout remain unconfirmed.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
