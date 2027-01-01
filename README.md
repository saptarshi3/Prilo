![Prism — Search Windows with Alt + Space](assets/banner.png)

# Prism · Windows search and app launcher

Prism is a portable **Windows x64 desktop search tool** written in Rust. Press **Alt + Space** to find a file by name, launch an app, open a Windows setting, or search the web. The local index lives in memory, and local searches work offline.

**[Download Prism.exe](https://github.com/saptarshi3/Prism/releases/latest/download/Prism.exe)**  ·  [All releases](https://github.com/saptarshi3/Prism/releases)  ·  [Keyboard shortcuts](#keyboard-shortcuts)  ·  [Build from source](#build-from-source)

**Project status:** Prism is a personal, experimental Windows launcher. The v0.1.2 feature set is frozen. The software is supplied as is under the [MIT license](LICENSE). Only open files and shortcuts you trust, especially on removable drives. A single click can run an executable.

## Get started

1. Open **Releases** and download **Prism.exe** under **Assets**. The portable ZIP also includes the license. If you choose the ZIP, extract it first.
2. Save the executable in a permanent folder, such as a Prism folder under Documents. Double-click it. The release is unsigned. You can verify the file against the published checksum before running it.
3. Type **display**, single-click **Display**, or select it with the arrow keys and press **Enter**. Windows opens its display settings.
4. Bring Prism back with **Alt + Space**. Type **>** and choose **Launch at sign-in** if you want it available after every restart.

<p align="center"><img src="assets/search.png" width="720" alt="Prism displaying Windows settings, Display Color Calibration and a web search for display"></p>

The first scan runs in the background. You can type immediately. The results refresh when the scan finishes. Windows transparency and animation settings affect the appearance of the panel.

**Hide or quit?** Press **Ctrl + Q** or **Esc** to hide Prism. **Alt + Space** brings it back. To stop the process and release the shortcut, type `>quit` and press **Enter**.

## Try these searches

| Type this | What you get |
|---|---|
| `apps: paint` | Matching applications and shortcuts |
| `files: budget` | Local files and folders with budget in the name |
| `pdf: report` | PDF filenames containing report |
| `images: holiday` | Matching image filenames |
| `web: weather tomorrow` | A search in your default browser |
| `aygıt yöneticisi` | Device Manager, using its Turkish name |
| `(15+5)*3` | 60. Press Enter to copy it. |
| `convert one kilometer to meter` | 1000 meters. Press Enter to copy it. |
| `ChatGPT` or `apps: chatgpt` | Launch ChatGPT if it appears in your Windows Start Menu |
| `10 km to mi` | A conversion to miles |
| `C:\Windows` | Open the folder directly |
| `>` | Themes, search engines and sign-in options |

Prism searches names and paths you paste directly. To find a PDF, type part of its filename. Document text and image contents are outside the index.

Windows packaged apps are discovered at startup using the built-in Windows PowerShell command `Get-StartApps`. Allow a few seconds for this list to load. Restart Prism after installing a packaged app. If Windows blocks PowerShell, file and shortcut search still work.

## Performance on one Windows PC

| Prism v0.1.1 · five launches | Observed result |
|---|---:|
| Entries indexed per launch | 340,781 |
| Initial scan | 10.33–10.93 seconds |
| RAM after indexing (process working set) | 21.2–22.0 MiB |
| Median time to a changed result count | 119 ms |
| Range across 30 observed changes | 95–153 ms |

Run `./benchmark.ps1` in PowerShell after building with `./release.ps1`. It starts five fresh processes, waits for each scan to finish, samples memory after 600 ms, then submits eight queries per run. The timing includes the 90 ms typing delay and polling overhead. Only queries that changed the result count are timed. This measures a list update, not time to launch an app or finish rendering. The RAM figure excludes the temporary PowerShell process used during app discovery and does not represent peak use. Results depend on the machine, drives, filesystem cache and background activity.

Single-click a result to open it or copy an answer. Clicking a section heading or dragging between rows cancels the click.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| **Alt + Space** | Show or hide Prism |
| **↑** / **↓** | Move the selection one result |
| **Page Up** / **Page Down** | Move eight results |
| **Enter** | Open the selection or copy an answer |
| **Esc** | Hide the launcher |
| **Ctrl + A** | Select the entire query. Press Backspace to clear it. |
| **Ctrl + Q** | Hide Prism and keep Alt + Space active |

In extended mode, Prism opens on the display under the pointer. After three minutes without pointer movement, it prefers the built-in display and falls back to your primary screen. The panel centers within the available work area.

## Preferences and privacy

Type **>** to choose a light or dark theme, select Google, Bing or DuckDuckGo, or change sign-in behavior. Restart Prism for theme changes. Frequently launched apps rise among similarly matching apps.

- **Local files.** Prism scans user folders and Start Menu shortcuts first, followed by local fixed, removable and RAM drives with drive letters. It skips inaccessible locations, junctions, symbolic links and selected system, development and cache directories.
- **Refresh.** Changes in common user folders and the Start Menu trigger a rescan. Other locations refresh on the 30-minute cycle. Restart for an immediate scan.
- **Storage.** The filename index is rebuilt at launch. Preferences and hashed launch identifiers with counts are stored in `%LOCALAPPDATA%\Prism`.
- **Web.** Choosing a web result sends the query to the selected provider through your default browser. Opening a link visits that address.

## Troubleshooting

**Alt + Space opens another launcher.** Exit other copies and any utility using the shortcut, then restart Prism. If the other app starts at sign-in, check Windows Startup Apps.

**A file is missing.** Wait for the first scan to finish, check the drive is connected, and search for a distinctive part of the filename. Up to 256 indexed matches are returned per query. Use a filter to narrow the list.

**Updating or removing Prism.** Disable launch at sign-in under **>** before moving or deleting the executable. Type **>quit** and press **Enter** to exit completely. Replace the executable to update, then re-enable sign-in if desired. To uninstall, delete the executable and optionally remove `%LOCALAPPDATA%\Prism` to clear the saved preferences and ranking.

## Build from source

Use 64-bit Windows and the stable Rust **x86_64-pc-windows-gnu** toolchain. From the project directory in PowerShell:

```powershell
cargo test --locked
.\release.ps1
```

The script compiles the release, embeds the multi-resolution Windows icon, and writes the portable executable, ZIP and SHA-256 checksum to `dist`. To check a downloaded executable, compare the following result with **SHA256SUMS.txt** from the same release:

```powershell
Get-FileHash .\Prism.exe -Algorithm SHA256
```

## Security and local data

Prism does not read clipboard history. Copying an answer replaces the current clipboard contents. Windows clipboard history or sync may retain that answer. Prism stores launch counts with hashed identifiers in `%LOCALAPPDATA%\Prism\launches.tsv`. Hashes are not encryption. A selected web search or URL opens in your browser and shares its contents with that site.

Prism uses Windows Shell to open results. Local file associations and shortcuts can execute programs. The optional sign-in setting changes the current user's Run registry entry. The portable EXE is unsigned. Compare its SHA-256 digest with the release checksum before running it. A checksum verifies file integrity, not publisher identity.

## License and credits

Prism is distributed under the [MIT License](LICENSE). The bilingual Windows catalog adapts material from [Spotlight for Windows](https://github.com/mondieuu/spotlight-for-windows). The original copyright and permission notice are included in the license.

