# OptimalFood

https://github.com/user-attachments/assets/fa72cc62-bc39-4965-861c-f244ba9c01e3

[Watch the 8 second promo](promo/promo.mp4)

A small, local-first food diary. Search for a food, enter how much you ate in grams, then see the day's calories and nutrients. No account, app server or network requests from the page.

![OptimalFood with a sample banana entry and daily nutrient totals](optimalfood-preview.png)

## Run it

Download `index.html` and open it in a modern browser. No install or build is needed. If your browser blocks storage for local files, serve it on your own machine:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Then open `http://127.0.0.1:8000`. Use the same address (or the same file path when opening a file) each time: another address, browser profile or device may have a separate diary.

## Log a meal

1. Search for a starter food, choose a result, enter grams and select **Add food**. Use the arrow keys to browse matches and Enter to choose one.
2. If a food is missing, choose **Food not listed? Use its label**. Enter the grams eaten and the label's calories per 100 g. Protein, carbs, fat and fibre are optional. Label entries don't include vitamins or minerals.
3. Review daily totals, move between dates, and remove entries as needed. Open **Daily targets** to adjust the sample targets.

For a quick check, 150 g of banana should show 134 kcal. Open the previous day to see a separate diary, return to today, and reload. The entry should still be there. Remove it when finished.

Starter nutrient values are approximate per-100-g estimates, not brand-specific measurements. A zero means none listed, not necessarily none in the food. The sample targets aren't personal nutrition advice.

## Privacy and storage

The diary and targets are stored unencrypted in this browser using `localStorage`. The app keeps the previous diary and target storage keys. Clearing browser data can erase entries. Open **Back up or restore diary** to download a local JSON backup of every logged day and any saved daily targets. Restore fills missing days and targets without replacing existing ones. Backups are not encrypted, so keep them somewhere private. There is no sync or account.

## Architecture

```mermaid
flowchart TD
    A["index.html: food search and meal form"] --> B["Starter food list or your label values"]
    B --> C["Calculate nutrients for the portion in grams"]
    C --> D["Render diary and daily totals"]
    D <-->|"Diary and targets"| E["Browser localStorage"]
```

## Local setup

```mermaid
flowchart TD
    A["Download index.html"] --> B["Open in a modern browser"]
    A --> C["Optional: serve on localhost with Python"]
    C --> D["Use the same local address each time"]
```
## Edit the starter food catalog

`catalog/foods.json` is the source for the starter foods built into `index.html`.
The Rust tool checks the food names and per-100-g values, then generates only the
marked catalog block. Rust is needed to edit the catalog, not to open the app.

1. Edit `catalog/foods.json`. Keep existing food names stable: saved diary entries
   use those names to look up nutrition. Keep the current units and document the
   source of any new estimates.
2. From the repo root, run `cargo run --locked --manifest-path catalog/Cargo.toml -- --write`.
3. Commit both `catalog/foods.json` and the updated `index.html`. To check for
   stale generated data without writing, use the same command with `--check`.
   Run `cargo test --locked --manifest-path catalog/Cargo.toml` for the validator tests.
