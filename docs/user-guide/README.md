# Valheim Mod Manager: user guide

The Valheim Mod Manager is a Windows app that installs and switches mods for Valheim for you. You pick mods from a
list, the app downloads them, and the Play button starts the game with them. This project is work in progress:
some parts are still changing, and the server part is experimental.

The screenshots come from version 0.6.0.

## Contents

- [Install](#install)
- [First five minutes](#first-five-minutes)
- [Browse](#browse)
- [Installed](#installed)
- [Config](#config)
- [Log](#log)
- [Profiles](#profiles)
- [Play menu](#play-menu)
- [Settings](#settings)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Server companion (experimental)](#server-companion-experimental)
- [Troubleshooting](#troubleshooting)

## Install

1. Open https://github.com/drloloto/valheim-mod-manager/releases/latest.
2. Download the one file that ends in `-setup.exe`.
3. Run it. The setup asks how to install.
4. Choose **Install (recommended)** or **Portable**. Both are described below.
5. Finish the setup and start **Valheim Mod Manager**.

Windows SmartScreen may warn that the setup is not from a known publisher. The setup is not code-signed yet.
Follow the prompt to run it anyway only if you downloaded it from the link above.

### Install or Portable

- **Install (recommended):** adds a Start menu entry, updates from within the app and an uninstaller. Profiles and settings
  are kept in your Windows user profile.
- **Portable:** keeps the app, profiles and settings in one folder that you choose. There is no Start menu entry
  and no uninstaller. The app stores its `data` folder next to the program file.

### Updates

- **Installed version:** the app checks for a new version once at startup. It asks before it downloads anything.
  Confirm in the **Install version …?** dialog, and the app restarts after the update.
- **Portable version:** the app does not update itself. Download the newest `-setup.exe` again, choose
  **Portable**, and select the same folder as before. The `data` folder stays as it is.

## First five minutes

1. Start the app. The status bar at the bottom shows **Valheim found** when the game is detected.
   If it shows **Valheim not found**, see [Troubleshooting](#valheim-not-found).
2. Create a profile. A profile is a named mod list. Press `Ctrl+N` or open the profile menu next to the profile name
   and choose **New profile…**. Type a name and click **Create**.

   ![New profile dialog with a name typed in](screenshots/01-new-profile.png)
   _The New profile dialog asks only for a name._

3. Add a mod. Open **Browse**, find a mod and click **+ Add** on its row.
4. Check the mod. Open **Installed**. The mod is listed with the status **Up to date**.
   The base pack **BepInExPack_Valheim** and other required mods appear there too, as **Dependency**.
5. Click **Play**. The app syncs the profile and starts Valheim through Steam.

## Browse

**Browse** lists every mod in the mod index. The index comes from Thunderstore and, if enabled, Hexium.

![Browse list with the filter Flags is not Deprecated](screenshots/02-browse.png)
_The filters are on the left, the mods in the middle. The counter above the list shows how many mods match._

- **Search:** type in the field at the top. The menu next to it limits the search to **All fields**, **Name**,
  **Description** or **Author**.
- **Search syntax:** `name:arrow`, `desc:"fire arrow"` and `author:azumatt` search one field. A word with a
  leading `-` excludes mods that contain it.
- **Sort:** click **Relevance** to choose another sort. Use the arrow to switch between ascending and descending.
- **Filters:** the left column has sections for **Status**, **Category** and more. Click a value to include it.
  Right-click a value to exclude it. Use **+ Filter** above the list to add a filter by field.
- **Remove a filter:** click the **×** on a filter chip. Click **Clear** at the top of the column to remove all of them.
- **Columns:** the icon next to the sort button opens **Columns and density**.
- **Details:** click a row once. The right side shows the mod, its tabs **Details**, **Readme**, **Changelog** and
  **Wiki**, and its dependencies.

![Details panel of AzuCraftyBoxes with the buttons Remove from profile and Thunderstore](screenshots/03-browse-details.png)
_The details panel shows the mod's description and the buttons to add or remove it. Links open the mod's page._

- **Add or remove one mod:** use **+ Add** on the row, or **Add to profile** / **Remove from profile** in the details panel.
- **Select several mods:** hold `Shift` and click for a range, or press `Ctrl+A` for all rows. Right-click for the menu.
- **Several at once:** with more than one row selected, a bar appears at the bottom. Click **Add to profile**,
  **Update** or **Remove**. Turn on **Also select dependencies** to add the required mods too.

![Filter menu open with the entries Status, Category, Author and more](screenshots/04-browse-filter.png)
_The **+ Filter** menu lists the fields you can filter by._

If you click a link to another site, the app asks **Open external link?** first. It opens in your default browser.

## Installed

**Installed** lists the mods in the active profile.

![Installed list with three own mods, two dependencies and the button Update all](screenshots/05-installed.png)
_Each row shows whether the mod is on, its version, its status and where it came from._

- **Turn a mod on or off:** click the switch in the **ON** column. A disabled mod stays in the profile, but the game does not load it.
- **Filter the list:** type in **Filter installed mods**, or use the tabs **All**, **Yours**, **Dependencies** and **Updates**.
- **Update one mod:** when a row shows **Update**, click it. A dialog shows the changelog first.
  Nothing is downloaded until you confirm.
- **Update all:** click **Update all**. The app shows the changes for all mods before it downloads anything.
- **Pin a version:** right-click a row and choose **Pin version**. Pinned mods are skipped by updates. Choose
  **Unpin version** to undo it.
- **Add a local mod:** click the file icon with the plus (**Local mod…**) next to **Update all**, or drop a `.zip` or `.dll` file on the list. Only `.zip` and `.dll` files are accepted.
- **Dependencies:** a mod that another mod needs shows **Dependency** in the **Source** column, and the text
  **Required by** names the mods that need it.
- **Remove:** select rows and press `Del`.

## Config

**Config** edits the settings files (`.cfg`) of the mods in the active profile.

![Config page with the file advize.PlantEverything.cfg and its settings with switches and sliders](screenshots/06-config.png)
_Pick a file on the left. Each setting has a short description and its allowed values._

- **Choose a file:** click a file name on the left. Use **Filter files…** to find one.
- **Change a value:** use the switch, the box or the drop-down on the right.
- **Reset a value:** click the reset icon next to it. The text **Default:** shows the default value.
- **Save:** click **Save** or press `Ctrl+S`. **Discard** drops your unsaved changes.
- **Open the folder:** click **Open config folder** to see all files on disk.

Most mods create their config file on the first game start. If the list is empty, start the game once.

## Log

**Log** shows the log file that BepInEx writes while the game runs.

![Log page with BepInEx startup lines and one orange warning line](screenshots/07-log.png)
_Warnings appear in orange. The log updates while the game runs._

- **Filter by level:** the buttons **Fatal**, **Error**, **Warning**, **Message**, **Info** and **Debug** show or hide lines.
- **Search:** type in **Search log…**.
- **Follow:** keep **Follow** on to see new lines as they arrive.
- **Clear** empties the view. **Open folder** opens the folder that holds the log file.

## Profiles

A profile is one mod list with its own configs. You can keep several, for example one for each group of friends.
Only one profile is active at a time. The active profile is the one that **Play** starts.

### Create, switch, rename, copy, delete

- **Switch:** open the profile menu (the arrow next to the profile name at the top) and click another profile.
  You can also open **Profiles** with `Ctrl+P` and double-click a profile.
- **Create:** choose **New profile…** in the profile menu, or press `Ctrl+N`.
- **Rename:** open **Profiles** (`Ctrl+P`), click **Edit** on the card and change **Name** on the **General** tab.
- **Copy:** on the same tab, click **Clone…**. The copy has the same mods and configs.
- **Delete:** open the profile with **Edit** and click **Delete profile** at the bottom. Confirm in the dialog. Its mods,
  configs and log are deleted too.

![Profiles window with one card for the active profile and the card New profile](screenshots/08-profiles.png)
_The Profiles window shows one card per profile. Each card has a Play button and an Edit button._

### Import a profile

You can import profiles from r2modman or Thunderstore Mod Manager.

- **From this PC:** open **Profiles** (`Ctrl+P`), choose **Import**, then **Import from r2modman / TMM…**. The app lists the profiles it finds.
  Choose **Import** next to one of them. Your original profile stays as it is.
- **By code:** open **Profiles** (`Ctrl+P`), choose **Import**, then **Paste profile code…**. Paste the code and click **Import**.
- **From a file:** choose **Import** and **File (.r2z)…**, then pick the file.

In the import dialog, you can set a name, import the configs, and choose whether all mods are downloaded and enabled
at once. If you do not choose that, the profile is created and you install the mods later from **Installed**.

### Share a profile

To send your mod list to a friend, create a code or export a file.

1. Open **Profiles** (`Ctrl+P`) and open your profile with **Edit**.
2. Open the **Share & export** tab.
3. Click **Create code**. The code is copied to the clipboard. Send it to your friend.
4. Or click **Export (.r2z)…** to save the profile as a file. The file also works with r2modman and Thunderstore Mod Manager.

The status bar at the bottom right also has **Copy profile code** for the active profile.

![Share and export tab with the buttons Create code, Export (.r2z)… and Publish as modpack](screenshots/10-share.png)
_The tab has three options: a code, a file export, and a Thunderstore modpack._

**Publish as modpack** uploads the profile to Thunderstore. It needs a team token in **Settings** under **Thunderstore**.
Most players do not need it.

## Play menu

**Play** starts Valheim with the active profile. While the app starts the game, the button shows **Starting…**.
The arrow next to **Play** opens more options.

![Play menu open with the items Launch without mods (vanilla), Open game folder and Show log](screenshots/12-play-menu.png)
_The arrow next to Play opens three options._

- **Launch without mods (vanilla):** starts Valheim without any mod. Use it to check whether a problem comes from a mod.
- **Open game folder:** opens the Valheim game folder.
- **Show log:** opens the **Log** page.

If a mod in the profile is not installed, the app shows **Profile is incomplete** before it starts the game.
Click **Install now** to install the missing mods first. Click **Start anyway** to start without them.

## Settings

Open **Settings** with the gear icon or `Ctrl+,`. Changes save on their own. The section names are on the left.

| Setting                         | Section   | What it does                                                                                              |
| ------------------------------- | --------- | --------------------------------------------------------------------------------------------------------- |
| Valheim folder                  | Game      | Where `valheim.exe` is. Leave it empty to find the game through Steam.                                    |
| steam.exe                       | Game      | Needed to start the game through Steam. The field shows **detected automatically** when the app finds it. |
| Parallel downloads              | Downloads | How many mods download at once. 1 to 16, 4 is recommended.                                                |
| Refresh index                   | Downloads | How often the mod list is refreshed: 15 min, 30 min, 1 h or 4 h.                                          |
| Show NSFW mods                  | Downloads | Off: mods marked NSFW do not appear in Browse.                                                            |
| Include Hexium                  | Downloads | Adds Hexium as a second mod store. Mods that both stores have come from Thunderstore.                     |
| Language                        | Interface | **System**, **Deutsch** or **English**. The app starts in English.                                        |
| Check for updates automatically | Updates   | Checks once at startup. Nothing is downloaded until you confirm.                                          |
| Download cache                  | Storage   | **Clear** deletes downloaded packages. They are downloaded again when needed.                             |
| Data folder                     | Storage   | Shows where profiles, cache and settings are stored. **Open** opens it.                                   |

The token fields under **Thunderstore** and **GitHub access token** are for publishing and for maintainers.

## Keyboard shortcuts

`Ctrl` is the Control key.

| Key                  | Action                                  |
| -------------------- | --------------------------------------- |
| `Ctrl+K` or `Ctrl+F` | Go to the search field                  |
| `Ctrl+1` to `Ctrl+4` | Browse, Installed, Config, Log          |
| `Ctrl+,`             | Settings                                |
| `Ctrl+N`             | New profile                             |
| `Ctrl+P`             | Profiles window                         |
| `Ctrl+Enter`         | Play                                    |
| `F5`                 | Refresh the mod index                   |
| `Ctrl+S`             | Save the open config file (Config page) |
| `Ctrl+A`             | Select all rows in a list               |
| `Shift+click`        | Select a range of rows                  |
| `Del`                | Remove the selected mods (Installed)    |

## Server companion (experimental)

The **Server & sync** tab in a profile is for a shared game server. A companion program runs next to the server
and keeps the server's mod list and your profile in step. It is still in development. You do not need it:
everything else in the app works without it. The setup and the details are in
[the companion README](../../apps/companion/README.md).

## Troubleshooting

### Valheim not found

The status bar shows **Valheim not found**. Open **Settings**, and in the **Valheim folder** field, choose the folder
that holds `valheim.exe`. Leave the field empty if you want the app to find the game through Steam.

### Red "not installed" banner

A red banner says that mods of the profile are not installed, and that the game would start without them.
Click **Install now** in the banner.

### A mod breaks the game

1. Start with **Play** arrow > **Launch without mods (vanilla)**. If the game starts, a mod causes the problem.
2. Open **Log** and look for orange (warning) or red (error) lines. The name in brackets, for example
   `[Warning:EquipmentAndQuickSlots]`, shows which mod wrote the line.
3. Open **Installed** and switch the suspect mod off with its **ON** switch. Then start with **Play** again.
4. If files are missing or broken, open **Profiles** (`Ctrl+P`), click **Edit** and then **Repair** on the **General** tab.

### A mod version is missing from the index

The mod index can lack a version of a mod. For example, this happens when Hexium is switched off in **Settings**.
In that case the app installs the newest version it knows about, and it does not show a notice.
Switch **Include Hexium** on again and compare the version in **Installed** with the one you expect.
