# Bushlamp privacy

Last updated: January 2, 2027

Bushlamp has no accounts, ads or tracking, and its makers don't run a server that receives your data. What it saves stays on your PC.

Bushlamp was called Wardlight until January 2, 2027. It's the same app, and it keeps the settings and matches you already had.

## What Bushlamp reads on your PC

- From the League client: your Riot ID, rank, champions, match history, champ select and settings.
- From a running game: the live game information League offers to apps on your PC.
- From League's files: your minimap size and the pictures of profile borders.
- From the game's picture on your screen: the champion names on the loading screen, and the names of offered augments in ARAM Mayhem. While augment cards are shown, it checks their names several times a second, to notice a reroll. The picture is read on your PC, and isn't saved or sent anywhere.

Bushlamp doesn't ask for or store your Riot password.

## What Bushlamp saves on your PC

- Your settings, match history, rank history and notes.
- Players you looked up, and the names of players in your saved matches.
- Downloaded builds and pictures, so they don't have to load again. The large pictures take up to 60 MB.

## What leaves your PC

| Goes to | What is sent | When |
| --- | --- | --- |
| Riot's Data Dragon | A request for champion, item and picture files. The large pictures include your 12 most played champions, so the request names those champions, but not you or your account | When Bushlamp needs game data, and ahead of time so pictures show at once. After a League patch it asks whether each picture changed |
| OP.GG | Champion, opponent champion, role, game mode and chosen rank | When Bushlamp loads builds, tips or tier lists, and when you open a role on the Auto page, to suggest bans |
| OP.GG | The champions dealt to you and on the bench in ARAM | In champ select, to load their win rates and builds. Win rates are kept for 20 hours |
| MetaBot.GG | A request for its public ARAM Mayhem pages: the list of champions, the list of augments, and the pages of the champions dealt to you or whose build you open, with the champion's name in the address. No player or account is named | Only when Bushlamp's own copy of these numbers is missing, more than three days old, or lacks the champion. At most once every 20 hours for each page |
| OP.GG | The Riot ID and region of a player you look up, never your own account | Only if you turn on past seasons |
| GitHub | A request for the newest version, with Bushlamp's own version number. The installer is downloaded only after you click | When the window opens, at most every six hours, unless you turn off "Look for new versions" in Settings |
| GitHub | A request for a small list of items that can't be bought together, with Bushlamp's own version number | When the list on your PC is older than the current League patch, at most every six hours until the new one is there. Not when "Look for new versions" is off |
| GitHub | A request for one file with MetaBot.GG's ARAM Mayhem numbers for all champions. No champion, player or account is named | When Mayhem numbers are needed: in champion select, on the loading screen, for the grades in game, or when you open a Mayhem build. At most every six hours, or once an hour if the file couldn't be loaded |
| Microsoft | A download of WebView2, a Windows part Bushlamp needs | Only during installation, if your PC doesn't have it |
| YouTube or MetaBot.GG | Opens the page in your browser | Only when you click a link |

Like any website, these services can see your IP address when your PC connects. Their own privacy policies apply.

Some League features, such as player search and match history, go through your League client to Riot.

## Your choices

- Turn off past seasons in Settings to stop sending Riot IDs to OP.GG.
- Turn off the loading screen tags and the Mayhem augment grades on the Overlay page to stop reading the screen.
- Turn off "Look for new versions" to stop asking GitHub for updates and for the item list. Bushlamp still asks GitHub for the ARAM Mayhem numbers when it needs them.
- Uninstall Bushlamp and tick "Delete the application data" to remove what it saved. Otherwise it stays on your PC.

## If you appear in someone else's Bushlamp

That copy is on their PC, so we can't see or delete it.

## Changes and contact

Changes appear on this page with a new date. For questions, open an issue at https://github.com/Fihee/wardlight-download/issues. Issues are public, so please leave out private details.
