# OptimalFood

A Cronometer-inspired nutrition tracker. Private and local-first: every entry
lives in your own browser's local storage. No account, no server, nothing
leaves your device.

## Run it

Open `index.html` in any browser. That's it — no build, no install, no sign-in.

Optional, if you prefer serving it locally:

```sh
python3 -m http.server 8000
# then open http://localhost:8000
```

## What it does

- **Diary per day** — search ~38 common foods, enter grams, log the entry.
  Navigate between days; each day is stored separately.
- **Energy + macronutrients** — calories, protein, carbs, fat and fibre with
  progress against daily targets.
- **Micronutrients** — vitamin C, D, B12, A, folate, calcium, iron, magnesium,
  potassium and zinc, shown as % of daily target, Cronometer-style.
- **Editable daily targets** — open "Daily targets" to adjust any value.

Nutrient values are per 100 g, from standard reference data.

## Privacy

The repository is private and the app runs fully offline in your browser.
Data is keyed to `localStorage` on the device and browser profile you use.
