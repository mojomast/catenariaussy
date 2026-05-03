# Catenaria

Catenaria is a local-first Rust web app for conservative household hanging-load planning. It helps estimate sag ratio, hidden horizontal tension, midpoint clearance, anchor confidence, consequence class, and inspection steps for everyday suspended spans such as string lights, curtains, banners, clotheslines, photo lines, lightweight plant displays, drying racks, and temporary displays.

The app is intentionally educational. It does **not** certify anchors, structures, trees, railings, ceilings, adhesive mounts, person-supporting rigs, electrical installations, climbing/fall-protection systems, children’s swings, overhead storage, or storm-rated outdoor installations.

## Features

- Mobile-friendly single-page web interface served by Axum.
- `GET /` embedded HTML/CSS/JavaScript planner and visualization.
- `GET /api/sample` sample patio-light setup JSON.
- `POST /api/analyze` conservative sag/tension and risk analysis.
- Domain logic in `src/lib.rs` with typed serde models and unit tests.
- Thin server launcher in `src/main.rs`.
- Risk card with green/yellow/red/outside-scope bands.
- Catenary/parabolic explainer values:
  - sag ratio,
  - midpoint clearance,
  - estimated total load,
  - hidden horizontal tension,
  - support reaction per anchor,
  - straightness multiplier compared with 10% sag.
- Anchor and consequence screening for adhesive hooks, unknown drywall, railings, fence posts, ceiling hooks, outdoor weather, dynamic tugging, head-height zones, and human/pet loads.
- Recommendation card, setup checklist, inspection prompts, and visualization points.

## Run

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd ~/builds/catenaria
cargo run -- --host 127.0.0.1 --port 8080
```

Open <http://127.0.0.1:8080>.

CLI help:

```bash
cargo run -- --help
```

## API

### `GET /api/sample`

Returns a complete example `AnalyzeRequest`.

### `POST /api/analyze`

Example:

```bash
curl -s http://127.0.0.1:8080/api/analyze \
  -H 'content-type: application/json' \
  -d '{
    "title":"Patio string lights over walkway",
    "setup_type":"string_lights",
    "consequence":"walkway_obstruction",
    "geometry":{"span_m":5.0,"left_height_m":2.4,"right_height_m":2.4,"desired_sag_m":0.25,"minimum_clearance_m":2.05,"crosses_walkway":true},
    "load":{"load_type":"distributed","total_weight_kg":2.0,"item_count":12,"wet_multiplier":1.15,"outdoor":true,"wind_or_dynamic":true,"human_or_pet_load":false},
    "anchor":{"anchor_type":"screw_hook","substrate":"stud_or_post","install_confidence":"medium","user_rating_kg":null},
    "notes":"example"
  }'
```

## Development and verification

Required tournament-slot commands:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd ~/builds/catenaria
cargo fmt --check
cargo test
cargo build --release
./target/release/catenaria --help
```

## Safety boundaries

Catenaria uses rough household measurements and simplified shallow-sag mechanics to explain tradeoffs. Real installations depend on line material, knots, clips, anchor geometry, substrate quality, moisture, creep, fatigue, misuse, and dynamic events. If a failure could injure someone, damage electrical systems, support people/pets, fall near heads/beds/cribs/stairs, break glass, or create an outdoor storm hazard, choose rated hardware and appropriate professional guidance instead of relying on this planner.
