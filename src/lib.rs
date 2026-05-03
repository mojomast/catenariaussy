use axum::{
    extract::Json,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};

pub const SAFETY_NOTICE: &str = "Educational planning only: Catenaria does not certify anchors, structures, trees, railings, ceilings, adhesive mounts, person-supporting rigs, electrical installations, or storm-rated outdoor setups.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupType {
    StringLights,
    CurtainWire,
    Clothesline,
    BannerGarland,
    PhotoLine,
    PlantLine,
    DryingRack,
    ProjectorScreen,
    HammockLike,
    TemporaryDisplay,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadType {
    Distributed,
    Point,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorType {
    ScrewHook,
    AdhesiveHook,
    TensionRod,
    FencePost,
    TreeStrap,
    Railing,
    CeilingHook,
    WallStudKnown,
    WallStudUnknown,
    Masonry,
    DrywallOnly,
    Furniture,
    TemporaryStand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Substrate {
    StudOrPost,
    Masonry,
    Drywall,
    Fence,
    Tree,
    Railing,
    Furniture,
    PaintedSurface,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsequenceClass {
    HarmlessDecoration,
    RentalDamageSensitive,
    BreakableObject,
    WalkwayObstruction,
    NearHeadBedCribStair,
    ElectricalAdjacent,
    OutdoorStormExposure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallConfidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskBand {
    Green,
    Yellow,
    Red,
    OutsideScope,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeometryInput {
    pub span_m: f64,
    pub left_height_m: f64,
    pub right_height_m: f64,
    pub desired_sag_m: f64,
    pub minimum_clearance_m: f64,
    #[serde(default)]
    pub crosses_walkway: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadInput {
    pub load_type: LoadType,
    pub total_weight_kg: f64,
    #[serde(default = "one")]
    pub item_count: u32,
    #[serde(default = "one_f64")]
    pub wet_multiplier: f64,
    #[serde(default)]
    pub outdoor: bool,
    #[serde(default)]
    pub wind_or_dynamic: bool,
    #[serde(default)]
    pub human_or_pet_load: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnchorInput {
    pub anchor_type: AnchorType,
    pub substrate: Substrate,
    pub install_confidence: InstallConfidence,
    #[serde(default)]
    pub user_rating_kg: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeRequest {
    pub title: String,
    pub setup_type: SetupType,
    pub consequence: ConsequenceClass,
    pub geometry: GeometryInput,
    pub load: LoadInput,
    pub anchor: AnchorInput,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Point2 {
    pub x_m: f64,
    pub y_m: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SagPlan {
    pub title: String,
    pub risk_band: RiskBand,
    pub sag_ratio: f64,
    pub midpoint_clearance_m: f64,
    pub clearance_state: String,
    pub estimated_total_load_n: f64,
    pub horizontal_tension_n: f64,
    pub support_reaction_n_each: f64,
    pub straightness_multiplier_vs_10_percent_sag: f64,
    pub anchor_confidence: String,
    pub consequence_summary: String,
    pub recommendation_card: String,
    pub mechanisms: Vec<String>,
    pub checklist: Vec<String>,
    pub inspection_log_prompts: Vec<String>,
    pub visualization: Vec<Point2>,
    pub safety_notice: String,
}

fn one() -> u32 {
    1
}
fn one_f64() -> f64 {
    1.0
}

pub fn sample_request() -> AnalyzeRequest {
    AnalyzeRequest {
        title: "Patio string lights over a walkway".to_string(),
        setup_type: SetupType::StringLights,
        consequence: ConsequenceClass::WalkwayObstruction,
        geometry: GeometryInput {
            span_m: 5.0,
            left_height_m: 2.4,
            right_height_m: 2.4,
            desired_sag_m: 0.25,
            minimum_clearance_m: 2.05,
            crosses_walkway: true,
        },
        load: LoadInput {
            load_type: LoadType::Distributed,
            total_weight_kg: 2.0,
            item_count: 12,
            wet_multiplier: 1.15,
            outdoor: true,
            wind_or_dynamic: true,
            human_or_pet_load: false,
        },
        anchor: AnchorInput {
            anchor_type: AnchorType::ScrewHook,
            substrate: Substrate::StudOrPost,
            install_confidence: InstallConfidence::Medium,
            user_rating_kg: None,
        },
        notes: "Example shows why more sag or a middle support can reduce hidden sideways pull."
            .to_string(),
    }
}

pub fn analyze(input: AnalyzeRequest) -> Result<SagPlan, String> {
    validate(&input)?;

    let span = input.geometry.span_m;
    let sag = input.geometry.desired_sag_m;
    let sag_ratio = sag / span;
    let avg_support_height = (input.geometry.left_height_m + input.geometry.right_height_m) / 2.0;
    let support_height_delta = (input.geometry.left_height_m - input.geometry.right_height_m).abs();
    let midpoint_clearance_m = avg_support_height - sag - support_height_delta * 0.25;

    let mut load_multiplier = input.load.wet_multiplier.max(1.0);
    if input.load.outdoor {
        load_multiplier *= 1.15;
    }
    if input.load.wind_or_dynamic {
        load_multiplier *= 1.5;
    }
    if input.load.human_or_pet_load {
        load_multiplier *= 2.0;
    }
    if matches!(input.load.load_type, LoadType::Point | LoadType::Mixed) {
        load_multiplier *= 1.25;
    }

    let estimated_total_load_n = input.load.total_weight_kg * 9.80665 * load_multiplier;
    // Parabolic shallow-sag approximation for a uniformly loaded cable: H ~= W L / (8 sag).
    // For point/mixed loads this remains a conservative household explainer, not certification.
    let horizontal_tension_n = estimated_total_load_n * span / (8.0 * sag);
    let vertical_each = estimated_total_load_n / 2.0;
    let support_reaction_n_each = (horizontal_tension_n.powi(2) + vertical_each.powi(2)).sqrt();
    let ten_percent_sag_h = estimated_total_load_n * span / (8.0 * (0.10 * span));
    let straightness_multiplier_vs_10_percent_sag = horizontal_tension_n / ten_percent_sag_h;

    let mut points = 0_i32;
    let mut mechanisms = Vec::new();

    if sag_ratio < 0.03 {
        points += 4;
        mechanisms
            .push("very shallow sag ratio creates large hidden horizontal tension".to_string());
    } else if sag_ratio < 0.06 {
        points += 2;
        mechanisms
            .push("shallow sag ratio raises anchor force; straighter is not safer".to_string());
    } else if sag_ratio > 0.18 {
        points += 1;
        mechanisms.push("large sag can create clearance and access conflicts".to_string());
    } else {
        mechanisms
            .push("sag is in a practical planning band for many light household spans".to_string());
    }

    if span > 6.0 {
        points += 2;
        mechanisms.push(
            "long span amplifies sag/tension sensitivity; add an intermediate support".to_string(),
        );
    } else if span > 3.5 {
        points += 1;
        mechanisms.push("moderate span: recheck after settling and weather".to_string());
    }

    if midpoint_clearance_m < input.geometry.minimum_clearance_m {
        points += 3;
        mechanisms.push("midpoint sag conflicts with the requested clearance".to_string());
    }
    if input.geometry.crosses_walkway && midpoint_clearance_m < 2.1 {
        points += 3;
        mechanisms.push("walkway/head-height zone needs extra clearance or relocation".to_string());
    }

    if input.load.total_weight_kg > 10.0 {
        points += 3;
        mechanisms.push(
            "heavy suspended load is outside ordinary decoration/light-duty planning".to_string(),
        );
    } else if input.load.total_weight_kg > 4.0 {
        points += 2;
        mechanisms.push("load is high enough that anchor rating and substrate matter".to_string());
    }
    if matches!(input.load.load_type, LoadType::Point | LoadType::Mixed) {
        points += 2;
        mechanisms
            .push("point loads concentrate force and can make the line rotate or slip".to_string());
    }
    if input.load.outdoor {
        points += 1;
        mechanisms.push(
            "outdoor exposure adds rainwater weight, UV/temperature changes, and wind".to_string(),
        );
    }
    if input.load.wind_or_dynamic {
        points += 2;
        mechanisms.push("dynamic tugging/wind can greatly exceed the static estimate".to_string());
    }
    if input.load.human_or_pet_load || matches!(input.setup_type, SetupType::HammockLike) {
        points += 10;
        mechanisms.push("person/pet-supporting or hammock-like rigs are outside scope without rated hardware and professional guidance".to_string());
    }

    points += anchor_points(
        input.anchor.anchor_type,
        input.anchor.substrate,
        input.anchor.install_confidence,
    );
    mechanisms.push(anchor_mechanism(&input.anchor));

    points += consequence_points(input.consequence);
    mechanisms.push(consequence_mechanism(input.consequence));

    if let Some(rating_kg) = input.anchor.user_rating_kg {
        let demand_kgf_each = support_reaction_n_each / 9.80665;
        if demand_kgf_each > rating_kg * 0.5 {
            points += 3;
            mechanisms.push(format!(
                "estimated support reaction {:.1} kgf is too close to the entered {:.1} kg rating after household derating",
                demand_kgf_each, rating_kg
            ));
        }
    }

    let outside_scope = input.load.human_or_pet_load
        || matches!(input.setup_type, SetupType::HammockLike)
        || input.load.total_weight_kg > 20.0
        || matches!(
            input.consequence,
            ConsequenceClass::NearHeadBedCribStair | ConsequenceClass::ElectricalAdjacent
        ) && input.load.total_weight_kg > 5.0;

    let risk_band = if outside_scope {
        RiskBand::OutsideScope
    } else if points >= 10 {
        RiskBand::Red
    } else if points >= 5 {
        RiskBand::Yellow
    } else {
        RiskBand::Green
    };

    let clearance_state = if midpoint_clearance_m < input.geometry.minimum_clearance_m {
        "clearance conflict: increase anchor height, shorten span, add support, or reduce sag only if anchor forces remain acceptable".to_string()
    } else if input.geometry.crosses_walkway && midpoint_clearance_m < 2.1 {
        "marginal walkway clearance: move the span or add a support before guests/children use the area".to_string()
    } else {
        "clearance appears acceptable for the entered minimum, but recheck after settling"
            .to_string()
    };

    let anchor_confidence = anchor_confidence_summary(&input.anchor);
    let consequence_summary = consequence_summary(input.consequence).to_string();
    let recommendation_card = recommendation(risk_band, sag_ratio, &input);
    let checklist = checklist(&input, risk_band);
    let inspection_log_prompts = vec![
        "After first hour: measure midpoint sag and look for anchor rotation or slip.".to_string(),
        "After first day/use: check knot/clip tightening, fray, stretch, and new clearance conflicts.".to_string(),
        "After rain/wind/laundry wetting: remove load if sag increased or anchors moved.".to_string(),
        "Before guests/children/pets: confirm no head-height, door, stair, crib, glass, or electrical-adjacent hazard.".to_string(),
    ];

    Ok(SagPlan {
        title: input.title,
        risk_band,
        sag_ratio: round3(sag_ratio),
        midpoint_clearance_m: round2(midpoint_clearance_m),
        clearance_state,
        estimated_total_load_n: round1(estimated_total_load_n),
        horizontal_tension_n: round1(horizontal_tension_n),
        support_reaction_n_each: round1(support_reaction_n_each),
        straightness_multiplier_vs_10_percent_sag: round2(
            straightness_multiplier_vs_10_percent_sag,
        ),
        anchor_confidence,
        consequence_summary,
        recommendation_card,
        mechanisms,
        checklist,
        inspection_log_prompts,
        visualization: visualization(
            span,
            input.geometry.left_height_m,
            input.geometry.right_height_m,
            sag,
        ),
        safety_notice: SAFETY_NOTICE.to_string(),
    })
}

fn validate(input: &AnalyzeRequest) -> Result<(), String> {
    if input.geometry.span_m <= 0.1 || input.geometry.span_m > 50.0 {
        return Err("span_m must be between 0.1 and 50.0 meters".to_string());
    }
    if input.geometry.desired_sag_m <= 0.0 || input.geometry.desired_sag_m >= input.geometry.span_m
    {
        return Err("desired_sag_m must be positive and less than span_m".to_string());
    }
    if input.geometry.left_height_m < 0.0 || input.geometry.right_height_m < 0.0 {
        return Err("support heights cannot be negative".to_string());
    }
    if input.geometry.minimum_clearance_m < 0.0 {
        return Err("minimum_clearance_m cannot be negative".to_string());
    }
    if input.load.total_weight_kg <= 0.0 || input.load.total_weight_kg > 200.0 {
        return Err("total_weight_kg must be between 0 and 200 kg".to_string());
    }
    if input.load.wet_multiplier < 1.0 || input.load.wet_multiplier > 5.0 {
        return Err("wet_multiplier must be between 1.0 and 5.0".to_string());
    }
    Ok(())
}

fn anchor_points(anchor: AnchorType, substrate: Substrate, confidence: InstallConfidence) -> i32 {
    let mut p = match anchor {
        AnchorType::AdhesiveHook => 4,
        AnchorType::TensionRod | AnchorType::DrywallOnly | AnchorType::WallStudUnknown => 3,
        AnchorType::FencePost
        | AnchorType::Railing
        | AnchorType::Furniture
        | AnchorType::TemporaryStand => 2,
        AnchorType::ScrewHook | AnchorType::CeilingHook | AnchorType::TreeStrap => 1,
        AnchorType::WallStudKnown | AnchorType::Masonry => 0,
    };
    p += match substrate {
        Substrate::Unknown | Substrate::Drywall | Substrate::PaintedSurface => 3,
        Substrate::Fence | Substrate::Railing | Substrate::Furniture => 2,
        Substrate::Tree => 1,
        Substrate::StudOrPost | Substrate::Masonry => 0,
    };
    p += match confidence {
        InstallConfidence::Low => 2,
        InstallConfidence::Medium => 1,
        InstallConfidence::High => 0,
    };
    p
}

fn consequence_points(consequence: ConsequenceClass) -> i32 {
    match consequence {
        ConsequenceClass::HarmlessDecoration => 0,
        ConsequenceClass::RentalDamageSensitive | ConsequenceClass::BreakableObject => 2,
        ConsequenceClass::WalkwayObstruction | ConsequenceClass::OutdoorStormExposure => 3,
        ConsequenceClass::NearHeadBedCribStair | ConsequenceClass::ElectricalAdjacent => 5,
    }
}

fn anchor_mechanism(anchor: &AnchorInput) -> String {
    match anchor.anchor_type {
        AnchorType::AdhesiveHook => "adhesive hooks are derated for sustained shear/peel, heat, humidity, texture, and falling-object consequence".to_string(),
        AnchorType::TensionRod => "tension rods depend on friction and can slip under sag-induced sideways pull".to_string(),
        AnchorType::DrywallOnly | AnchorType::WallStudUnknown => "unknown drywall/stud engagement has low confidence for sustained sideways load".to_string(),
        AnchorType::FencePost => "fence posts can flex or loosen under horizontal cable tension".to_string(),
        AnchorType::TreeStrap => "tree straps need rated hardware, bark protection, and non-person-load boundaries".to_string(),
        AnchorType::Railing => "railings may not be designed for sideways suspended-line pull".to_string(),
        AnchorType::CeilingHook => "ceiling hooks need known framing/joist engagement and falling-object screening".to_string(),
        AnchorType::WallStudKnown | AnchorType::ScrewHook | AnchorType::Masonry => "mechanical anchoring into known solid substrate improves confidence but is not certification".to_string(),
        AnchorType::Furniture | AnchorType::TemporaryStand => "movable supports can tip, rotate, or migrate as line tension changes".to_string(),
    }
}

fn consequence_mechanism(consequence: ConsequenceClass) -> String {
    match consequence {
        ConsequenceClass::HarmlessDecoration => "low consequence: still protect paint, eyes, pets, and tripping paths".to_string(),
        ConsequenceClass::RentalDamageSensitive => "rental-damage sensitive: avoid high-tension adhesive or paint-loaded setups".to_string(),
        ConsequenceClass::BreakableObject => "breakable suspended items raise falling-object consequence".to_string(),
        ConsequenceClass::WalkwayObstruction => "walkway obstruction: sag and settlement can become a head/trip hazard".to_string(),
        ConsequenceClass::NearHeadBedCribStair => "near head, bed, crib, or stair: consequence is high; relocate or use rated professional guidance".to_string(),
        ConsequenceClass::ElectricalAdjacent => "electrical-adjacent hanging is high consequence and outside ordinary decoration planning".to_string(),
        ConsequenceClass::OutdoorStormExposure => "storm exposure can add wind, rainwater weight, motion fatigue, and anchor creep".to_string(),
    }
}

fn consequence_summary(consequence: ConsequenceClass) -> &'static str {
    match consequence {
        ConsequenceClass::HarmlessDecoration => {
            "Low consequence if it drops, assuming no walkway or child/pet interaction."
        }
        ConsequenceClass::RentalDamageSensitive => {
            "Avoid paint peel, wall dents, and deposit-risky high-tension anchors."
        }
        ConsequenceClass::BreakableObject => {
            "Falling pieces could break glass/ceramic/plastic; reduce load and consequence zone."
        }
        ConsequenceClass::WalkwayObstruction => {
            "Sag or settlement could enter a path; clearance controls the decision."
        }
        ConsequenceClass::NearHeadBedCribStair => {
            "High consequence location; move it or use rated/professional support."
        }
        ConsequenceClass::ElectricalAdjacent => {
            "Electrical-adjacent suspended loads are outside this household planner."
        }
        ConsequenceClass::OutdoorStormExposure => {
            "Outdoor loads need weather removal plans and post-storm inspection."
        }
    }
}

fn anchor_confidence_summary(anchor: &AnchorInput) -> String {
    let confidence = match anchor.install_confidence {
        InstallConfidence::Low => "low install confidence",
        InstallConfidence::Medium => "medium install confidence",
        InstallConfidence::High => "high install confidence",
    };
    format!("{:?} on {:?}: {}. Prefer known rated mechanical support where consequence is not harmless.", anchor.anchor_type, anchor.substrate, confidence)
}

fn recommendation(risk: RiskBand, sag_ratio: f64, input: &AnalyzeRequest) -> String {
    let sag_advice = if sag_ratio < 0.06 {
        "Increase sag where clearance permits or add a middle support; a straighter line sharply raises anchor tension."
    } else if sag_ratio > 0.18 {
        "Sag is generous; focus on clearance, door/window paths, and appearance."
    } else {
        "Sag is not near-straight; keep a recheck plan for settling and load changes."
    };
    let risk_advice = match risk {
        RiskBand::Green => "Proceed only as a light-duty, inspectable household setup.",
        RiskBand::Yellow => "Revise before installing: reduce load, shorten span, improve anchors, or add support.",
        RiskBand::Red => "Do not install as entered; choose a lower-consequence location or mechanically rated support plan.",
        RiskBand::OutsideScope => "Outside scope: use rated hardware/professional guidance; this app will not certify the setup.",
    };
    let anchor_advice = if matches!(input.anchor.anchor_type, AnchorType::AdhesiveHook) {
        " Avoid adhesive for sustained, outdoor, overhead, or non-harmless loads."
    } else {
        " Prefer known solid substrate and keep pull direction aligned with the hardware."
    };
    format!("{} {}{}", risk_advice, sag_advice, anchor_advice)
}

fn checklist(input: &AnalyzeRequest, risk: RiskBand) -> Vec<String> {
    let mut items = vec![
        "Measure span, support heights, desired sag, and the actual lowest point after loading.".to_string(),
        "Keep people, pets, doors, stairs, cribs, beds, glass, and electrical runs out of the fall/swing path.".to_string(),
        "Use knots/clips/straps that cannot slide into a concentrated point load; remove damaged line.".to_string(),
    ];
    if input.load.outdoor {
        items.push("For outdoor use, remove or slacken before storms and recheck after rain, heat, or wind.".to_string());
    }
    if matches!(input.anchor.anchor_type, AnchorType::AdhesiveHook) {
        items.push("Adhesive mount: limit to light, harmless, short-duration decorations and follow surface/removal directions.".to_string());
    }
    if matches!(risk, RiskBand::Red | RiskBand::OutsideScope) {
        items.push("Do not use this plan as entered; reduce consequence and obtain rated support guidance.".to_string());
    } else {
        items.push(
            "Label a recheck time: first hour, first day, and after any load/weather change."
                .to_string(),
        );
    }
    items
}

fn visualization(span: f64, left_h: f64, right_h: f64, sag: f64) -> Vec<Point2> {
    let n = 24;
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let x = span * t;
            let support_line = left_h + (right_h - left_h) * t;
            let droop = 4.0 * sag * t * (1.0 - t);
            Point2 {
                x_m: round2(x),
                y_m: round2(support_line - droop),
            }
        })
        .collect()
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

pub fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/sample", get(api_sample))
        .route("/api/analyze", post(api_analyze))
}

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn api_sample() -> Json<AnalyzeRequest> {
    Json(sample_request())
}

async fn api_analyze(Json(payload): Json<AnalyzeRequest>) -> impl IntoResponse {
    match analyze(payload) {
        Ok(plan) => (StatusCode::OK, Json(serde_json::json!(plan))).into_response(),
        Err(error) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": error })),
        )
            .into_response(),
    }
}

pub const INDEX_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>Catenaria — Hanging Load Planner</title>
<style>
:root{font-family:Inter,system-ui,sans-serif;color:#172033;background:#f6f3ed}body{margin:0}main{max-width:1120px;margin:auto;padding:24px}.hero,.card{background:white;border:1px solid #e0dbd1;border-radius:20px;padding:20px;margin:14px 0;box-shadow:0 10px 30px #0001}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px}label{display:grid;gap:6px;font-weight:650;font-size:.92rem}input,select,textarea,button{font:inherit;border:1px solid #c9c0b1;border-radius:12px;padding:10px;background:#fff}button{background:#1f6f64;color:white;border:0;font-weight:800;cursor:pointer}.warn{background:#fff6db;border-color:#ead28a}.red{background:#ffe8e2}.green{background:#e7f6ed}.risk{font-size:1.5rem;font-weight:900}.muted{color:#5d6675}.cols{display:grid;grid-template-columns:1fr 1fr;gap:14px}@media(max-width:800px){.cols{grid-template-columns:1fr}}svg{width:100%;height:260px;background:#f9fbff;border-radius:14px;border:1px solid #dde5f0}code{white-space:pre-wrap}.pill{display:inline-block;padding:4px 8px;border-radius:999px;background:#eef2f7;margin:3px}</style>
</head>
<body><main>
<section class="hero"><h1>Catenaria</h1><p>Conservative catenary sag mechanics for household hanging-load planning. Estimate sag ratio, hidden horizontal tension, clearance risk, anchor confidence, and failure consequence before installing string lights, clotheslines, banners, curtains, plant lines, or displays.</p><p><strong>Not certification:</strong> educational estimates only; no person-supporting, overhead heavy storage, electrical, climbing, swing, structural, or storm-rated claims.</p></section>
<section class="card"><h2>Hanging setup card</h2><div class="grid">
<label>Title<input id="title" value="Patio string lights over walkway"></label>
<label>Setup<select id="setup_type"><option value="string_lights">String lights</option><option value="curtain_wire">Curtain wire</option><option value="clothesline">Clothesline</option><option value="banner_garland">Banner/garland</option><option value="photo_line">Photo line</option><option value="plant_line">Plant line</option><option value="drying_rack">Drying rack</option><option value="projector_screen">Projector/screen</option><option value="hammock_like">Hammock-like</option><option value="temporary_display">Temporary display</option><option value="custom">Custom</option></select></label>
<label>Span (m)<input id="span_m" type="number" step="0.1" value="5"></label><label>Desired sag (m)<input id="desired_sag_m" type="number" step="0.01" value="0.25"></label>
<label>Left height (m)<input id="left_height_m" type="number" step="0.05" value="2.4"></label><label>Right height (m)<input id="right_height_m" type="number" step="0.05" value="2.4"></label>
<label>Minimum clearance (m)<input id="minimum_clearance_m" type="number" step="0.05" value="2.05"></label><label>Total weight (kg)<input id="total_weight_kg" type="number" step="0.1" value="2"></label>
<label>Load type<select id="load_type"><option value="distributed">Distributed</option><option value="point">Point</option><option value="mixed">Mixed</option></select></label><label>Items/clips<input id="item_count" type="number" value="12"></label>
<label>Wet multiplier<input id="wet_multiplier" type="number" step="0.05" value="1.15"></label><label>Anchor<select id="anchor_type"><option value="screw_hook">Screw hook</option><option value="adhesive_hook">Adhesive hook</option><option value="tension_rod">Tension rod</option><option value="fence_post">Fence/post</option><option value="tree_strap">Tree strap</option><option value="railing">Railing</option><option value="ceiling_hook">Ceiling hook</option><option value="wall_stud_known">Wall stud known</option><option value="wall_stud_unknown">Wall stud unknown</option><option value="masonry">Masonry</option><option value="drywall_only">Drywall only</option><option value="furniture">Furniture</option><option value="temporary_stand">Temporary stand</option></select></label>
<label>Substrate<select id="substrate"><option value="stud_or_post">Stud/post</option><option value="masonry">Masonry</option><option value="drywall">Drywall</option><option value="fence">Fence</option><option value="tree">Tree</option><option value="railing">Railing</option><option value="furniture">Furniture</option><option value="painted_surface">Painted surface</option><option value="unknown">Unknown</option></select></label>
<label>Install confidence<select id="install_confidence"><option value="medium">Medium</option><option value="low">Low</option><option value="high">High</option></select></label>
<label>Consequence<select id="consequence"><option value="walkway_obstruction">Walkway obstruction</option><option value="harmless_decoration">Harmless decoration</option><option value="rental_damage_sensitive">Rental damage</option><option value="breakable_object">Breakable object</option><option value="near_head_bed_crib_stair">Near head/bed/crib/stair</option><option value="electrical_adjacent">Electrical adjacent</option><option value="outdoor_storm_exposure">Outdoor storm</option></select></label>
<label><span><input id="crosses_walkway" type="checkbox" checked> Crosses walkway</span></label><label><span><input id="outdoor" type="checkbox" checked> Outdoor</span></label><label><span><input id="wind_or_dynamic" type="checkbox" checked> Wind/tug/dynamic</span></label><label><span><input id="human_or_pet_load" type="checkbox"> Human/pet load</span></label>
</div><p><button onclick="analyze()">Analyze setup</button> <button onclick="loadSample()" type="button">Load sample</button></p></section>
<section class="cols"><div id="result" class="card warn"><h2>Recommendation</h2><p>Run an analysis to create a hanging load card.</p></div><div class="card"><h2>Sag visualization</h2><svg id="viz" viewBox="0 0 600 260" role="img" aria-label="Sag curve visualization"></svg><p class="muted">Curve is a parabolic explainer for planning, not a structural drawing.</p></div></section>
</main><script>
const $=id=>document.getElementById(id); const num=id=>Number($(id).value);
function payload(){return {title:$('title').value,setup_type:$('setup_type').value,consequence:$('consequence').value,geometry:{span_m:num('span_m'),left_height_m:num('left_height_m'),right_height_m:num('right_height_m'),desired_sag_m:num('desired_sag_m'),minimum_clearance_m:num('minimum_clearance_m'),crosses_walkway:$('crosses_walkway').checked},load:{load_type:$('load_type').value,total_weight_kg:num('total_weight_kg'),item_count:Math.max(1,Math.round(num('item_count'))),wet_multiplier:num('wet_multiplier'),outdoor:$('outdoor').checked,wind_or_dynamic:$('wind_or_dynamic').checked,human_or_pet_load:$('human_or_pet_load').checked},anchor:{anchor_type:$('anchor_type').value,substrate:$('substrate').value,install_confidence:$('install_confidence').value,user_rating_kg:null},notes:''}}
async function loadSample(){const r=await fetch('/api/sample'); const s=await r.json(); for(const [k,v] of Object.entries(s.geometry)) if($(k)) typeof v==='boolean'?$(k).checked=v:$(k).value=v; for(const [k,v] of Object.entries(s.load)) if($(k)) typeof v==='boolean'?$(k).checked=v:$(k).value=v; for(const [k,v] of Object.entries(s.anchor)) if($(k)&&v!==null) $(k).value=v; $('title').value=s.title; $('setup_type').value=s.setup_type; $('consequence').value=s.consequence; analyze();}
async function analyze(){const res=await fetch('/api/analyze',{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(payload())}); const data=await res.json(); if(!res.ok){$('result').innerHTML='<h2>Error</h2><p>'+data.error+'</p>'; return;} render(data); draw(data.visualization);}
function render(d){const cls=d.risk_band==='green'?'green':(d.risk_band==='yellow'?'warn':'red'); $('result').className='card '+cls; $('result').innerHTML=`<h2>${d.title}</h2><div class="risk">${d.risk_band.toUpperCase()}</div><p>${d.recommendation_card}</p><p><span class="pill">Sag ratio ${d.sag_ratio}</span><span class="pill">Clearance ${d.midpoint_clearance_m} m</span><span class="pill">Horizontal tension ${d.horizontal_tension_n} N</span><span class="pill">Reaction each ${d.support_reaction_n_each} N</span><span class="pill">${d.straightness_multiplier_vs_10_percent_sag}× vs 10% sag</span></p><h3>Mechanisms</h3><ul>${d.mechanisms.map(x=>`<li>${x}</li>`).join('')}</ul><h3>Checklist</h3><ul>${d.checklist.map(x=>`<li>${x}</li>`).join('')}</ul><h3>Inspection prompts</h3><ul>${d.inspection_log_prompts.map(x=>`<li>${x}</li>`).join('')}</ul><p class="muted">${d.safety_notice}</p>`}
function draw(points){const svg=$('viz'); if(!points||!points.length){svg.innerHTML='';return;} const xs=points.map(p=>p.x_m), ys=points.map(p=>p.y_m); const minX=Math.min(...xs), maxX=Math.max(...xs), minY=Math.min(...ys)-.2, maxY=Math.max(...ys)+.2; const sx=x=>40+(x-minX)/(maxX-minX)*520; const sy=y=>220-(y-minY)/(maxY-minY)*180; const path=points.map((p,i)=>(i?'L':'M')+sx(p.x_m).toFixed(1)+' '+sy(p.y_m).toFixed(1)).join(' '); svg.innerHTML=`<line x1="40" y1="220" x2="560" y2="220" stroke="#ccd"/><path d="${path}" fill="none" stroke="#1f6f64" stroke-width="5"/><circle cx="${sx(points[0].x_m)}" cy="${sy(points[0].y_m)}" r="7" fill="#172033"/><circle cx="${sx(points.at(-1).x_m)}" cy="${sy(points.at(-1).y_m)}" r="7" fill="#172033"/>`;}
analyze();
</script></body></html>"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shallow_sag_increases_tension_multiplier() {
        let mut input = sample_request();
        input.geometry.desired_sag_m = 0.1;
        let plan = analyze(input).unwrap();
        assert!(plan.straightness_multiplier_vs_10_percent_sag > 4.0);
        assert!(plan
            .mechanisms
            .iter()
            .any(|m| m.contains("horizontal tension")));
    }

    #[test]
    fn more_sag_lowers_horizontal_tension() {
        let mut shallow = sample_request();
        shallow.geometry.desired_sag_m = 0.15;
        let mut deeper = shallow.clone();
        deeper.geometry.desired_sag_m = 0.5;
        assert!(
            analyze(shallow).unwrap().horizontal_tension_n
                > analyze(deeper).unwrap().horizontal_tension_n
        );
    }

    #[test]
    fn adhesive_sustained_load_is_red_or_yellow() {
        let mut input = sample_request();
        input.anchor.anchor_type = AnchorType::AdhesiveHook;
        input.anchor.substrate = Substrate::PaintedSurface;
        input.load.total_weight_kg = 4.0;
        let plan = analyze(input).unwrap();
        assert!(matches!(plan.risk_band, RiskBand::Yellow | RiskBand::Red));
        assert!(plan.recommendation_card.contains("Avoid adhesive"));
    }

    #[test]
    fn hammock_like_is_outside_scope() {
        let mut input = sample_request();
        input.setup_type = SetupType::HammockLike;
        input.load.human_or_pet_load = true;
        let plan = analyze(input).unwrap();
        assert_eq!(plan.risk_band, RiskBand::OutsideScope);
    }

    #[test]
    fn clearance_conflict_is_reported() {
        let mut input = sample_request();
        input.geometry.desired_sag_m = 0.6;
        input.geometry.minimum_clearance_m = 2.2;
        let plan = analyze(input).unwrap();
        assert!(plan.clearance_state.contains("clearance conflict"));
    }

    #[test]
    fn outdoor_dynamic_adds_mechanisms() {
        let plan = analyze(sample_request()).unwrap();
        assert!(plan.mechanisms.iter().any(|m| m.contains("outdoor")));
        assert!(plan.mechanisms.iter().any(|m| m.contains("dynamic")));
    }

    #[test]
    fn known_stud_light_decoration_can_be_green() {
        let mut input = sample_request();
        input.consequence = ConsequenceClass::HarmlessDecoration;
        input.geometry.crosses_walkway = false;
        input.geometry.desired_sag_m = 0.45;
        input.load.total_weight_kg = 0.5;
        input.load.outdoor = false;
        input.load.wind_or_dynamic = false;
        input.anchor.anchor_type = AnchorType::WallStudKnown;
        input.anchor.install_confidence = InstallConfidence::High;
        let plan = analyze(input).unwrap();
        assert_eq!(plan.risk_band, RiskBand::Green);
    }

    #[test]
    fn invalid_span_rejected() {
        let mut input = sample_request();
        input.geometry.span_m = 0.0;
        assert!(analyze(input).is_err());
    }

    #[test]
    fn visualization_has_points_and_endpoints() {
        let plan = analyze(sample_request()).unwrap();
        assert_eq!(plan.visualization.len(), 25);
        assert_eq!(plan.visualization.first().unwrap().x_m, 0.0);
        assert_eq!(plan.visualization.last().unwrap().x_m, 5.0);
    }

    #[test]
    fn rating_too_close_adds_warning() {
        let mut input = sample_request();
        input.anchor.user_rating_kg = Some(2.0);
        let plan = analyze(input).unwrap();
        assert!(plan.mechanisms.iter().any(|m| m.contains("entered")));
    }
}
