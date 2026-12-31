# The web console

Your server has a page of its own: is it running, who is slow, what did it say, restart it. It keeps working when the server is stopped or has crashed, because the watchdog holds it, not the server.

## Opening it

**On Windows**, double-click the **Console** shortcut on the desktop while the server runs. Without the shortcut, `macca-server.exe --console`, run from your data folder, does the same: write the whole path of the program, the one the shortcut of your server has.

**On Linux**, with the account that runs the server:

```
sudo -u macca /opt/macca-server/start.sh --console
```

It prints a link that works once, for five minutes, and opens it when the machine has a screen. A rented machine has none. On your own computer, open a tunnel to it, leave it open, then paste the link in your browser:

```
ssh -L 40120:127.0.0.1:40120 your-machine
```

Keep the same number on both sides: the page only answers to its own address.

There is no password. The link proves that you are on the machine, with the account that runs the server. The page then stays open for as long as you want.

A server that runs as a service has no window to type in: this page is its console. In a container, the page listens inside the container only: start it with the network of the machine (`--network host`) to open it from there.

## From another computer, with the launcher

Off by default. Three lines open it to the people you choose:

1. `set console_remote 1`, in `config_sv.cfg`;
2. port 40120 in **UDP**, in the firewall of the machine (and of your host);
3. the right, in `permissions.cfg`: `add_ace group.admin console allow`.

They join your server once: from then on, their launcher shows a **Console** button on the page of your server. It proves who they are with their Macca identity, the one `status` shows. There is nothing to remember, and nothing to steal
but their computer.

| Right | What it gives |
|---|---|
| `console` | looking: the figures, the resources, the journal, and **everything the server says in its console** |
| `command.<name>` | this command too. From afar, a command always needs its own right, even one your resources leave open to all |
| `command.quit` | stopping and restarting the server |

A script sees a command sent from afar as typed in the console of the server (`source` is 0), and scripts give the console everything: that is why each command needs its right.
`add_ace group.admin command allow` gives them all. The page only shows what the person may do. A right you take back closes their page within two seconds.

Write these rights in `permissions.cfg`. A right typed in the console (`add_ace ...`) works too, but only the running server knows it: while the server is stopped or frozen, the file decides, and their page closes.

Never give `console` to `builtin.everyone`: from afar, that is anybody on the Internet, even someone who never joined your server.

**A password, if you want one.** `set console_password "..."` in `secrets.cfg`, eight characters at least. Whoever gives it gets the rights of `console.password`: write them in `permissions.cfg`, for instance
`add_ace console.password console allow`. After five wrong tries, an address waits five minutes; after sixty from anywhere, everybody does, so somebody who insists from many addresses
can keep it closed. Somebody whose own identity has the right never waits, and the password they typed is not even read. Everybody else gets the same refusal, whether the password is wrong, right but too soon, or
does not exist: strangers learn nothing. Give the right to people first: the password is the spare key, for the day you are on another PC.
Change it whenever you like, without restarting: the old one opens nothing more, and the pages it had opened close within seconds.

**Banned, somebody loses the console too**, whatever their rights, until the ban ends. On the machine itself, the console never asks who you are: nobody can lock you out of your own server.

**Who did it.** The journal and every kick or ban name a person as your server knows them: the name they last played under, with their Macca identifier. Nobody chooses the name you read there. Somebody who
never joined shows as a shortened identifier.

**Someone who has never joined your server** has no button. Give them this link: `macca://console/<your address>:40120/<public key>`. `macca-server.exe --key` prints the public key: it only tells the launcher
which server must answer. Never send a file of `data/keys`, `data/console.key` or `RECOVERY-KEY.txt` to anybody.

The page itself comes from the launcher, never from the server: your server only sends figures and text through an encrypted link, and the launcher checks the key of your server first.

## Players

**Players** shows who is on the server, since when, and their round trip. Choose one to kick or ban them. The reason comes first: the player reads it, and your team finds it again later.

**Been here** and **Banned** search everybody, by a name or by the start of an identifier; the page shows the 200 most recent and says how many there are. Somebody who left can still be banned, by their Macca identifier. In the console of the server, `bans` lists the bans and `unban #3` lifts the third one: that is the number of the ban, not of the player.

**Warn** sends your words to one player, and their history keeps it. The console says when they read it. That means their game said so: somebody who changes the scripts on their own PC can say it without looking.

**Announce**, on the home page, says something to everybody. The same things in the console: `warn 3 No vehicle in the green zone`, `announce The market opens in ten minutes`. A resource that already has a `warn` or an `announce` command keeps it.

**Macca carries the words, your server shows them**: it draws nothing in the game itself. A resource listens to the client events [`serverAnnouncement`](../reference/events/serverAnnouncement.md) and [`playerWarned`](../reference/events/playerWarned.md);
[`macca-example-notices`](<../../server/resources/[examples]/macca-example-notices>) is one to copy, in 25 languages. When no resource listens, nobody sees anything: the server console says so, once for each announcement, and for each warning,
which is then never said to be read.

From afar, the buttons need `command.warn`, `command.announce`, `command.kick`, `command.ban` and `command.unban`.

**What is kept**: one file, `data/players.db`. The Macca identifier of each player, the last name they used, their first and last visit, their time on the server, and what was decided about them: what, when, by whom and why, whether it came from this page, the
console, a command in the game or a script (`DropPlayer`). Never their address, nor anything else. A player who has not come back for a year is erased, with their history, unless a ban still keeps them out.

`set console_playerHistory 0` keeps nothing, and the page then shows only who is there. To erase what was kept, stop the program and delete the file; if the program was cut off, a `players.db-wal` may be left beside it: delete it too. Bans are in another file, `data/bans.json`: it alone keeps somebody out.

## When the server stops

- **Stop** (or `quit`, typed on the page) stops the server and keeps the page: start it again from there. `quit` in the window of the server ends everything, as before.
- **At a set hour**: on the home page, choose the hours of the day, those of this machine. Your resources are told 15, 5 and 1 minutes before (`serverAnnouncement`), and Macca reconnects the players. Nobody reads the warning unless a resource shows it: `macca-example-notices` does. **Skip this one** skips the next one, once. The hours are kept in `data/console.json`. A
  server that somebody stopped stays stopped, and an hour that passed while the machine was asleep is not made up for.
- **It stopped answering**: after a minute, it is started again, and the journal keeps a report. `set server_restartFrozen 0` leaves it as it is.
- **It crashed**: it comes back five seconds later, and the page says so with the report. After more than five crashes in ten minutes it stays stopped, until you start it from the page.
- **A setting is wrong**: the server does not start. The console of the page shows what it said. Fix it, then press **Start**.

The last two need the page to be open. With nobody looking, the program ends with an error code, so that your own service or script can react.

## Nobody can get in?

On Windows, the home page says so when the firewall closes your port to players: **Open the port** asks Windows, which asks you for the administrator's approval, on the screen of the server. A new version of the server is a new
program for Windows: the installer asks again at each update, and the page tells you if it was missed. When the port stays closed, the page says why: the approval was not given, or another rule of Windows blocks it.

It only sees the firewall of the machine. A home router and most hosts have their own: [How players reach your server](joining.md).

## Who can reach it

Nobody else, unless you open it to them with `console_remote`. The page listens on `127.0.0.1:40120`: this machine only, never the Internet.

| Setting, in `config_sv.cfg` | |
|---|---|
| `set console_port 40120` | The port. `0` closes the console. Two servers on one machine need two ports. A change counts from the next start of the program: restarting the server from the page is not enough. |
| `set console_remote 0` | `1` opens the same port in UDP to the people who have the right `console`. |
| `set server_restartFrozen 1` | `0` leaves a server that stopped answering as it is. |
| `set console_playerHistory 1` | `0` keeps nothing of the players who came: see [Players](#players). |

`--no-watchdog` has no web console: nothing would hold it while the server is stopped.

## Why is my server slow?

Open **Resources**. The top says whether your resources are to blame at all: the share of the time they take, and their share of what goes to the players. Below, the heaviest comes first.

Choose one and press **Find out why**. For ten seconds the server notes everything this resource does, then the page names the line of script and the event. The same thing in the console: `why garage`.

- **Average** is its time in each tick, one turn of all the scripts of the server: there are 60 per second, or what `scripting_serverTickRate` says. An average above 2.5 ms slows the others down.
- **Longest** above 10 ms is a hitch every player feels.
- **Sent per s** counts every player it was sent to: 2 KB to two hundred players is 400 KB.

More in [Finding what is slow](../scripting/measuring.md).

## What it does not do

It does not browse the folders of the machine, install a resource from the Internet, or run a command of Windows or Linux. Someone who steals the session of an administrator gets your server, not your machine.

Everything done here is written in **Journal**, crashes included, and kept for at least thirty days in `data/logs/console-<month>.jsonl`. The reports of the last five crashes are in `data/logs/crashes`. The values of `secrets.cfg` are masked in both, as they are in the console.
