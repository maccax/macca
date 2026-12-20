# Entity synchronization

The ideas. Where to work and how to try: [guide.md](guide.md).

How players see each other: their characters, their vehicles and the people around them. The server has the authority.
Each game simulates what it owns, and shows the rest as puppets that follow the positions received.

## The words

| Word | Meaning |
|---|---|
| **Entity** | a character or a vehicle known to the server, with a number only the server gives |
| **Owner** | the game that simulates the entity and publishes its movement |
| **Pose** | a position, a direction, a speed and a few gestures, at a given time |
| **Puppet** | the copy of an entity that belongs to somebody else |
| **Zone** | what is close enough to a player to be sent to them |

## The path of a pose

1. The owner's game writes its pose in memory shared with `macca-net`, which sends it on the fast lane.
2. The server checks it: the right owner, the right entity, a possible movement. What is impossible is dropped.
3. The server passes it on to the players who are close enough, more often for near entities than for far ones.
4. The receiving game shows the puppet slightly in the past, between two poses, so that the movement stays smooth.

A pose never creates an entity. Creating, removing, changing owner, taking a seat, changing outfit or weapon go through
the reliable lane.

## Rules to keep

- The server never trusts a value because a client sent it.
- A lost pose is never sent again: the next one replaces it.
- An old pose never moves an entity back.
- After a connection drops and comes back, no old pose is played again.
- The world of the server runs on its own thread: it never waits for scripts, and scripts never wait for it.

## Settings of a server

In `config_sv.cfg`, among others: `sync_zoneEnterMeters`, `sync_zoneExitMeters`, `sync_maxVisiblePeds`,
`sync_maxVisibleVehicles`.

## Where to look

| Subject | Code |
|---|---|
| The format of poses and messages | `crates/macca-sync` |
| The world of the server, zones and relay | `server/crates/macca-world` |
| The network | `server/crates/macca-network` |
| Measures and crowds of robots | `server/crates/macca-bench` |

## What can be improved

- smoother movement on foot and in vehicles when the connection is poor;
- more poses in the same amount of data;
- sharing the population of the street between players;
- gestures and animations.
