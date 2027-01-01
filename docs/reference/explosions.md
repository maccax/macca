# Explosions

The 68 kinds of explosion of the game, by the number that [AddExplosion](natives/FIRE/AddExplosion.md) takes. The damage is what a character takes in the middle, then at the
edge of the radius, in points of health, before your `damageScale`; the radius is in metres.

```lua
-- client: a molotov two metres in front of me
local at = GetOffsetFromEntityInWorldCoords(PlayerPedId(), vector3(0.0, 2.0, 0.0))
AddExplosion(at, 2, 1.0, true, false)
```

| Number | What it is | Damage | At the edge | Radius | Shakes the camera |
|---|---|---|---|---|---|
| 0 | Grenade | 200 | 75 | 6 | yes |
| 1 | Sticky bomb | 200 | 75 | 3 | yes |
| 2 | Molotov cocktail | 30 | 4 | 2 |  |
| 3 | Burst of flame that rises | 60 | 9 | 6 | yes |
| 4 | High-octane fuel | 50 | 5 | 5 | yes |
| 5 | Car | 600 | 60 | 7 | yes |
| 6 | Plane | 750 | 75 | 9 | yes |
| 7 | Petrol pump | 750 | 75 | 8.5 | yes |
| 8 | Jet of steam | 0.03 | 0.03 | 3 |  |
| 9 | Jet of flame | 100 | 100 | 1.5 |  |
| 10 | Water from a fire hydrant | 0 | 0 | 3 |  |
| 11 | Boat | 600 | 60 | 7 | yes |
| 12 | Bullet | 200 | 50 | 2 | yes |
| 13 | Smoke grenade | 0.15 | 0.075 | 3 |  |
| 14 | Tear gas | 0.15 | 0.075 | 3 |  |
| 15 | Gas canister | 150 | 100 | 3 | yes |
| 16 | Fire extinguisher | 75 | 50 | 1.5 |  |
| 17 | Train | 750 | 250 | 9 | yes |
| 18 | Exploding jet of flame | 30 | 4 | 2.5 |  |
| 19 | Vehicle bullet | 200 | 20 | 2 | yes |
| 20 | Bird dropping, looks like a grenade | 0 | 0 | 1 |  |
| 21 | Firework | 50 | 15 | 3 |  |
| 22 | Torpedo | 500 | 75 | 5 | yes |
| 23 | Torpedo under water | 500 | 75 | 5 | yes |
| 24 | Small burst with sparks | 50 | 75 | 3 | yes |
| 25 | Fireball, then a tall brown cloud | 500 | 75 | 6 | yes |
| 26 | Fireball, then a tall brown cloud, wide reach | 500 | 25 | 9 | yes |
| 27 | Fireball, then a tall brown cloud, very strong | 750 | 75 | 7.5 | yes |
| 28 | Flame, then a wide cloud of pale dust | 50 | 70 | 2 | yes |
| 29 | Fireball, then a tall brown cloud, second kind | 500 | 75 | 6 | yes |
| 30 | Nothing to see | 0 | 0 | 0.5 |  |
| 31 | Fireball, then a tall brown cloud, third kind | 480 | 75 | 6 | yes |
| 32 | Fireball turning into black smoke | 200 | 50 | 2 | yes |
| 33 | Tall jet of fire, then a big fireball | 500 | 75 | 5 | yes |
| 34 | Small blast without damage | 0 | 0 | 0.5 |  |
| 35 | Fan of bright sparks | 500 | 30 | 4 | yes |
| 36 | Jet of burning gas | 100 | 100 | 0.5 |  |
| 37 | Flare | 0 | 0 | 1 |  |
| 38 | Rocket | 500 | 50 | 7 | yes |
| 39 | Tanker | 500 | 50 | 10 | yes |
| 40 | Small blast, by far the most deadly | 3000 | 300 | 5 | yes |
| 41 | Small fireball with debris | 500 | 75 | 1.5 | yes |
| 42 | Blue flash, then fire rolling on the ground | 500 | 75 | 4.5 | yes |
| 43 | Huge blast, smoke and a fire that lasts | 750 | 75 | 10 | yes |
| 44 | Round fireball | 250 | 25 | 6.01 | yes |
| 45 | Truck | 600 | 60 | 6 | yes |
| 46 | Thin straight jet | 0 | 0 | 1.5 |  |
| 47 | Jet of thick white steam | 0 | 0 | 1.5 |  |
| 48 | Barely visible jet | 0 | 0 | 1.5 |  |
| 49 | Nothing to see, 2 | 0 | 0 | 1 |  |
| 50 | Small fireball in a grey cloud | 300 | 30 | 6 | yes |
| 51 | Big fireball with debris | 750 | 75 | 9 | yes |
| 52 | Light jet of steam | 0.03 | 0.03 | 1.5 |  |
| 53 | Burst of white sparks, then dust | 0.5 | 0 | 15 |  |
| 54 | Burst of earth and dust | 500 | 75 | 3 | yes |
| 55 | Fire, debris and a thick cloud | 200 | 50 | 7.5 | yes |
| 56 | Star-shaped blast with long trails | 500 | 50 | 7.5 | yes |
| 57 | Small blast, dark smoke | 0 | 0 | 0.5 |  |
| 58 | Small flash of fire | 125 | 25 | 1 | yes |
| 59 | Thin violet beam | 30 | 4 | 2 |  |
| 60 | Nothing to see, 3 | 25 | 10 | 1 | yes |
| 61 | White flash, then fire and white sparks | 600 | 60 | 7 | yes |
| 62 | Tall wide jet | 0 | 0 | 3 |  |
| 63 | Tall thin jet | 0 | 0 | 3 |  |
| 64 | Small white puff on the ground | 150 | 50 | 3 |  |
| 65 | Burst of pale scraps and dust | 75 | 50 | 1.5 |  |
| 66 | Burst of flame, then a fire on the ground | 30 | 4 | 1.25 |  |
| 67 | Nothing to see, 4 | 0 | 0 | 1.5 |  |
