# If your server is attacked

Two different things get called an attack, and they do not have the same answer.

**Someone hammers your door**: thousands of fake connections. The server handles this by itself.

**Someone fills your line**: more data than your connection can carry. No program on your machine can help, because the data has already arrived. Only your host, or a machine in front of yours, can drop it.

## What the server already does

You have nothing to set:
- one address can try 30 times at once, then 60 times a minute (`network_attemptsBurst`, `network_attemptsPerMinute`);
- when many people knock at once, each one first proves that they really receive at their address. Forged addresses get nowhere, and they never close the door to the person they imitate;
- a player whose scripts send more than 50 events a second, after a reserve of 200, sees the rest refused (`scripting_playerEventsPerSecond` and its neighbours). They stay connected. To send away
  the one who goes on for 20 seconds without a break: `set scripting_floodKickSeconds 20`;
- a player who gets cut keeps their slot for 30 seconds (`network_resumeSeconds`), and Macca brings them back by itself when the server answers;
- a connection that is let in and then says nothing gives its slot back: after 30 minutes without taking a file (`network_loadingSeconds`), or after 10 seconds for someone who waits in the launcher.

## Before it happens

| Do this | Why |
|---|---|
| Ask your host, before you pay: "Do you filter UDP floods, for a game, on any port?" | Many protections only cover websites |
| Give players a domain name, never an IP address | The day you move, you change one line in your DNS and nobody has anything to do: [joining.md](joining.md) |
| Set that DNS line's lifetime (TTL) to 300 seconds | Players follow you within five minutes instead of a day |
| Keep your website, your bot and your other programs on other machines | They give away your server's address, and they fall with it |
| Leave `web_showAddresses` at `0` | It would publish your players' addresses |
| Back up the whole `data` folder somewhere else, [with the server stopped](opening.md#keep-a-copy) | It is all you need to start again on another machine: [keys.md](keys.md) |

## A relay in front of your server

A relay is a small machine at a host that filters attacks. It passes your port on to your real server, in UDP and in TCP, and nobody sees the real address.

1. Give players the relay's name, never the address of your server.
2. In your firewall, accept that port from the relay only.
3. Every player now seems to come from the relay's address. Raise `network_attemptsBurst` and `network_attemptsPerMinute` well above your number of slots, and name admins and bans by Macca identifier, never by IP
   address. Only four downloads at a time are given to one address: let a file host send your files ([files.md](files.md)), or players download them once in the game.

If the relay's program runs on the same machine as your server, every player seems to play on that PC. Check that no line in `permissions.cfg` gives rights to `identifier.ip:127.0.0.1`.

If your server used its real address in public before, ask your host for a new one: the old one is written down somewhere.

## While it happens

- **Look at the console.** If it says that it ignores an address, someone is hammering your door, and the server is dealing with it.
- **Players lag or drop, and the console says nothing special**: your line is probably full. Call your host, with the time it started.
- **Do not restart again and again.** A server that keeps running keeps the slots of the players who got cut. A restart sends everyone away.
- **Moving to another machine**: stop the old server first, copy the whole folder with `data/keys`, start it over there, then change your DNS. Never run both at once.

## Afterwards

Do not pay someone who promises to stop: they come back. Keep the server's logs and your host's graphs, and file a complaint.
