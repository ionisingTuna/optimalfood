# OptimalFood

A Cronometer-inspired nutrition tracker. Local-first: every entry is stored
unencrypted in your own browser's local storage on the device you use. No
account, no server; the app makes no network requests.

## Run it

Open `index.html` in any browser. That's it — no build, no install, no sign-in.

Optional, if you prefer serving it locally:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
# then open http://localhost:8000 (loopback only, not reachable from the network)
```

## What it does

- **Diary per day** — search ~38 common foods, enter grams, log the entry.
  Navigate between days; each day is stored separately.
- **Energy + macronutrients** — calories, protein, carbs, fat and fibre with
  progress against daily targets.
- **Micronutrients** — vitamin C, D, B12, A, folate, calcium, iron, magnesium,
  potassium and zinc, shown as % of daily target, Cronometer-style.
- **Editable daily targets** — open "Daily targets" to adjust any value.

Nutrient values are approximate reference estimates per 100 g, compiled from
public nutrition references (USDA-style averages); brands and preparation
vary, so treat the built-in list as starter data and check your food's own
label. A 0 means none listed in this starter data, not a lab-measured zero.
Daily targets are editable examples, not personal nutrition advice.

## Privacy

The repository is private. The app runs fully offline in your browser and
makes no network requests; entries sit unencrypted in `localStorage` in the
browser profile on the device you use.
