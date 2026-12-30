wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::log::{self, Level};
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};

struct Plugin;

/// DIN 76-1:2025-10, table 1: external threads, form A (standard) / B (short).
/// Columns: P, g1 min A, g2 max A, g1 min B, g2 max B, r, d - dg.
const AUSSEN: [[f64; 7]; 24] = [
    [0.2, 0.45, 0.7, 0.25, 0.5, 0.1, 0.3],
    [0.25, 0.55, 0.9, 0.25, 0.6, 0.1, 0.4],
    [0.3, 0.6, 1.1, 0.3, 0.8, 0.2, 0.5],
    [0.35, 0.7, 1.2, 0.4, 0.9, 0.2, 0.6],
    [0.4, 0.8, 1.4, 0.5, 1.0, 0.2, 0.7],
    [0.45, 1.0, 1.6, 0.5, 1.1, 0.2, 0.7],
    [0.5, 1.1, 1.8, 0.5, 1.3, 0.3, 0.8],
    [0.6, 1.2, 2.1, 0.6, 1.5, 0.3, 1.0],
    [0.7, 1.5, 2.5, 0.8, 1.8, 0.4, 1.1],
    [0.75, 1.6, 2.6, 0.9, 1.9, 0.4, 1.2],
    [0.8, 1.7, 2.8, 0.9, 2.0, 0.4, 1.3],
    [1.0, 2.1, 3.5, 1.1, 2.5, 0.5, 1.6],
    [1.25, 2.7, 4.4, 1.5, 3.1, 0.6, 2.0],
    [1.5, 3.2, 5.3, 1.8, 3.8, 0.8, 2.3],
    [1.75, 3.9, 6.1, 2.1, 4.4, 0.9, 2.6],
    [2.0, 4.5, 7.0, 2.5, 5.0, 1.0, 3.0],
    [2.5, 5.6, 8.8, 3.2, 6.3, 1.3, 3.6],
    [3.0, 6.7, 10.5, 3.7, 7.5, 1.5, 4.4],
    [3.5, 7.7, 12.3, 4.7, 9.0, 1.8, 5.0],
    [4.0, 9.0, 14.0, 5.0, 10.0, 2.0, 5.7],
    [4.5, 10.5, 15.8, 5.5, 11.3, 2.3, 6.4],
    [5.0, 11.5, 17.5, 6.5, 12.5, 2.5, 7.0],
    [5.5, 12.5, 19.3, 7.5, 13.8, 2.8, 7.7],
    [6.0, 14.0, 21.0, 8.0, 15.0, 3.0, 8.3],
];

/// DIN 76-1:2025-10, table 2: internal threads, form C (standard) / D (short).
/// Columns: P, g1 min C, g2 max C, g1 min D, g2 max D, r, dg - D.
const INNEN: [[f64; 7]; 24] = [
    [0.2, 0.8, 1.2, 0.5, 0.9, 0.1, 0.1],
    [0.25, 1.0, 1.4, 0.6, 1.0, 0.1, 0.1],
    [0.3, 1.2, 1.6, 0.8, 1.3, 0.2, 0.1],
    [0.35, 1.4, 1.9, 0.9, 1.4, 0.2, 0.2],
    [0.4, 1.6, 2.2, 1.0, 1.6, 0.2, 0.2],
    [0.45, 1.8, 2.4, 1.1, 1.7, 0.2, 0.2],
    [0.5, 2.0, 2.7, 1.3, 2.0, 0.3, 0.3],
    [0.6, 2.4, 3.3, 1.5, 2.4, 0.3, 0.3],
    [0.7, 2.8, 3.8, 1.8, 2.8, 0.4, 0.3],
    [0.75, 3.0, 4.0, 1.9, 2.9, 0.4, 0.3],
    [0.8, 3.2, 4.2, 2.0, 3.0, 0.4, 0.3],
    [1.0, 4.0, 5.2, 2.5, 3.7, 0.5, 0.5],
    [1.25, 5.0, 6.7, 3.1, 4.9, 0.6, 0.5],
    [1.5, 6.0, 7.8, 3.8, 5.6, 0.8, 0.5],
    [1.75, 7.0, 9.1, 4.3, 6.4, 0.9, 0.5],
    [2.0, 8.0, 10.3, 5.0, 7.3, 1.0, 0.5],
    [2.5, 10.0, 13.0, 6.3, 9.3, 1.3, 0.5],
    [3.0, 12.0, 15.2, 7.5, 10.7, 1.5, 0.5],
    [3.5, 14.0, 17.7, 8.8, 12.7, 1.8, 0.5],
    [4.0, 16.0, 20.0, 10.0, 14.0, 2.0, 0.5],
    [4.5, 18.0, 23.0, 11.3, 16.0, 2.3, 0.5],
    [5.0, 20.0, 26.0, 12.5, 18.5, 2.5, 0.5],
    [5.5, 22.0, 28.0, 13.8, 20.0, 2.8, 0.5],
    [6.0, 24.0, 30.0, 15.0, 21.0, 3.0, 0.5],
];

/// Coarse threads from tables 1 and 2: nominal diameter, pitch.
const REGEL: [(f64, f64); 40] = [
    (1.0, 0.25), (1.2, 0.25), (1.4, 0.3), (1.6, 0.35), (1.7, 0.35), (1.8, 0.35),
    (2.0, 0.4), (2.2, 0.45), (2.3, 0.4), (2.5, 0.45), (2.6, 0.45), (3.0, 0.5),
    (3.5, 0.6), (4.0, 0.7), (4.5, 0.75), (5.0, 0.8), (6.0, 1.0), (7.0, 1.0),
    (8.0, 1.25), (10.0, 1.5), (12.0, 1.75), (14.0, 2.0), (16.0, 2.0), (18.0, 2.5),
    (20.0, 2.5), (22.0, 2.5), (24.0, 3.0), (27.0, 3.0), (30.0, 3.5), (33.0, 3.5),
    (36.0, 4.0), (39.0, 4.0), (42.0, 4.5), (45.0, 4.5), (48.0, 5.0), (52.0, 5.0),
    (56.0, 5.5), (60.0, 5.5), (64.0, 6.0), (68.0, 6.0),
];

/// DIN 509:2006-12 (DIN EN ISO 18388), form E/F, normal loading.
/// Columns: d1 over, d1 up to, r, t1, f, g approx. (F), t2 (F).
const DIN509_NORMAL: [[f64; 7]; 7] = [
    [1.6, 3.0, 0.2, 0.1, 1.0, 0.9, 0.1],
    [3.0, 18.0, 0.4, 0.2, 2.0, 1.1, 0.1],
    [10.0, 18.0, 0.6, 0.2, 2.0, 1.4, 0.1],
    [18.0, 80.0, 0.6, 0.3, 2.5, 2.1, 0.2],
    [18.0, 80.0, 0.8, 0.3, 2.5, 2.3, 0.2],
    [80.0, f64::INFINITY, 1.0, 0.4, 4.0, 3.2, 0.3],
    [80.0, f64::INFINITY, 1.2, 0.4, 4.0, 3.4, 0.3],
];
/// Increased fatigue strength; columns as above.
const DIN509_ERHOEHT: [[f64; 7]; 5] = [
    [18.0, 50.0, 1.0, 0.2, 2.5, 1.8, 0.1],
    [18.0, 50.0, 1.2, 0.2, 2.5, 2.0, 0.1],
    [50.0, 80.0, 1.6, 0.3, 4.0, 3.1, 0.2],
    [80.0, 125.0, 2.5, 0.4, 5.0, 4.8, 0.3],
    [125.0, f64::INFINITY, 4.0, 0.5, 7.0, 6.4, 0.3],
];

type V3 = [f64; 3];
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: V3, k: f64) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 { scale(a, 1.0 / dot(a, a).sqrt()) }

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        std::panic::set_hook(Box::new(|p| log::log(Level::Error, &p.to_string())));
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        match entry.as_str() {
            "freistich" => Ok(freistich(&params)?.to_string()),
            "freistich509" => Ok(freistich509(&params)?.to_string()),
            _ => Err(invalid("entry", format!("no entry `{entry}`"))),
        }
    }
}

fn freistich(p: &Value) -> Result<Value, PluginError> {
    let (body, cyl_index) = pick(p, "gewinde")?;
    let (body2, sh_index) = pick(p, "bund")?;
    if body != body2 {
        return Err(invalid("bund", "the thread face and the shoulder/end face must belong to the same body"));
    }
    let faces = run("model.faces", json!({ "body": body }))?;

    // Thread face: cylinder with axis and radius
    let cyl = face(&faces, cyl_index, "gewinde")?;
    if cyl["surface_type"] != "cylinder" {
        return Err(invalid("gewinde", "the thread face must be cylindrical"));
    }
    let origin = v3(&cyl["cylinder"]["origin"], "gewinde")?;
    let axis = unit(v3(&cyl["cylinder"]["axis"], "gewinde")?);
    let radius = num(&cyl["cylinder"]["radius"], "gewinde")?;

    // Shoulder / end face: plane perpendicular to the axis, its normal points to the thread
    let sh = face(&faces, sh_index, "bund")?;
    if sh["surface_type"] != "plane" {
        return Err(invalid("bund", "the shoulder or end face must be planar"));
    }
    let n = unit(v3(&sh["plane_normal"], "bund")?);
    let c = dot(n, axis);
    if c.abs() < 0.9999 {
        return Err(invalid("bund", "the shoulder or end face must be perpendicular to the thread axis"));
    }
    let u = scale(axis, c.signum());
    let s = add(origin, scale(axis, dot(sub(v3(&sh["point"], "bund")?, origin), axis)));

    // Bolt or hole?
    let cp = v3(&cyl["point"], "gewinde")?;
    let on = run("inspect.classify_points", json!({ "body": body, "points": [cp], "face": cyl["name"] }))?;
    let normal = v3(&on["results"][0]["normal"], "gewinde")?;
    let rel = sub(cp, origin);
    let radial = sub(rel, scale(axis, dot(rel, axis)));
    let innen = dot(normal, radial) < 0.0;

    // Nominal diameter, pitch and standard values
    let (d, pitch) = durchmesser(
        2.0 * radius,
        innen,
        p["steigung"].as_str().unwrap_or("auto"),
        p["bohrung"].as_str().unwrap_or("auto"),
    )?;
    let tabelle = if innen { &INNEN } else { &AUSSEN };
    let row = tabelle
        .iter()
        .find(|r| (r[0] - pitch).abs() < 1e-6)
        .ok_or_else(|| invalid("steigung", format!("no DIN 76 values for P = {pitch}")))?;
    let kurz = match p["form"].as_str().unwrap_or("normal") {
        "normal" => false,
        "kurz" => true,
        _ => return Err(invalid("form", "normal or kurz")),
    };
    let form = match (innen, kurz) {
        (false, false) => "A",
        (false, true) => "B",
        (true, false) => "C",
        (true, true) => "D",
    };
    let (g1, g2) = if kurz { (row[3], row[4]) } else { (row[1], row[2]) };
    let r = row[5];
    let dg = if innen { d + row[6] } else { d - row[6] };
    let rg = dg / 2.0;

    // Base = g1 min; 30° flank down to the selected face (bolt Ø, or the hole as modelled:
    // tap drill or nominal Ø), steeper only if g2 max would otherwise be exceeded
    let h = (radius - rg).abs();
    let lauf = (h * 3f64.sqrt()).min(g2 - g1);
    let winkel = (h / lauf).atan().to_degrees();
    let breite = g1 + lauf;
    if g1 < r + 0.01 {
        return Err(invalid("form", "the undercut is too short for the radius"));
    }

    // Check: material behind the shoulder/end face, thread long enough
    let e = senkrecht(axis);
    let at = |a: f64, b: f64| add(add(s, scale(u, a)), scale(e, b));
    let punkte = if innen {
        [at(-0.05, radius - 0.05), at(breite + 0.05, rg + 0.5)]
    } else {
        [at(-0.05, radius + 0.05), at(breite + 0.05, radius * 0.5)]
    };
    let probe = run("inspect.classify_points", json!({ "body": body, "points": punkte }))?;
    if probe["results"][0]["class"] != "inside" {
        return Err(invalid(
            "bund",
            if innen {
                "there is no material behind the end face: select the hole bottom or a step"
            } else {
                "the shoulder is not larger than the thread diameter"
            },
        ));
    }
    if probe["results"][1]["class"] != "inside" {
        return Err(invalid(
            "gewinde",
            format!(
                "{} is shorter than the undercut ({} mm) or the wall is too thin",
                if innen { "the tapped hole" } else { "the shaft" },
                fmt(breite)
            ),
        ));
    }

    // Profile in the axial section: x along the axis away from the shoulder, y radial
    let name = free_name(&format!("Undercut DIN 76-{form} M{}x{}", fmt(d), fmt(pitch)), &["", " Sketch"])?;
    let sketch = run(
        "sketch.create",
        json!({ "plane": { "origin": s, "x_dir": u, "y_dir": e }, "name": format!("{name} Sketch") }),
    )?;
    let sid = sketch["sketch"].clone();
    let q = r / std::f64::consts::SQRT_2;
    let (linie, bogen) = if innen {
        // Groove outwards to dg
        let rin = (radius - 1.0).max(radius * 0.5);
        let ende = g1 + lauf * (rg - rin) / h; // flank extended into the hole, past its wall
        (
            json!([[r, rg], [g1, rg], [ende, rin], [0.0, rin], [0.0, rg - r]]),
            json!({ "start": [0.0, rg - r], "through": [r - q, rg - r + q], "end": [r, rg] }),
        )
    } else {
        let aus = radius + 1.0;
        let ende = g1 + lauf * (aus - rg) / h; // flank extended beyond the thread Ø
        (
            json!([[r, rg], [g1, rg], [ende, aus], [0.0, aus], [0.0, rg + r]]),
            json!({ "start": [0.0, rg + r], "through": [r - q, rg + r - q], "end": [r, rg] }),
        )
    };
    run("sketch.line", json!({ "points": linie }))?;
    run("sketch.arc.three_point", bogen)?;
    run("sketch.finish", json!({}))?;
    let feature = run(
        "solid.revolve",
        json!({ "sketch": sid, "axis": { "type": "sketch_axis", "axis": "x" }, "operation": "cut", "targets": [body], "name": name }),
    )?;
    Ok(json!({
        "feature": feature["feature"], "name": name, "form": form, "innen": innen,
        "d": d, "steigung": pitch, "flaeche_d": 2.0 * radius, "dg": dg, "g1": g1,
        "breite": breite, "g2_max": g2, "r": r, "flankenwinkel": winkel
    }))
}

/// DIN 509 form E (cylinder machined only) / F (cylinder and face).
/// Axial section, x from the shoulder along the shaft, y radial: base at d1/2 - t1, radius r tangent
/// to base and shoulder (E), or to base and the 8° flank set back by t2 (F),
/// 15° run-out up to the width f.
fn freistich509(p: &Value) -> Result<Value, PluginError> {
    let (body, cyl_index) = pick(p, "welle")?;
    let (body2, sh_index) = pick(p, "bund")?;
    if body != body2 {
        return Err(invalid("bund", "the shaft face and the shoulder must belong to the same body"));
    }
    let faces = run("model.faces", json!({ "body": body }))?;
    let cyl = face(&faces, cyl_index, "welle")?;
    if cyl["surface_type"] != "cylinder" {
        return Err(invalid("welle", "the shaft face must be cylindrical"));
    }
    let origin = v3(&cyl["cylinder"]["origin"], "welle")?;
    let axis = unit(v3(&cyl["cylinder"]["axis"], "welle")?);
    let radius = num(&cyl["cylinder"]["radius"], "welle")?;
    let sh = face(&faces, sh_index, "bund")?;
    if sh["surface_type"] != "plane" {
        return Err(invalid("bund", "the shoulder must be planar"));
    }
    let n = unit(v3(&sh["plane_normal"], "bund")?);
    let c = dot(n, axis);
    if c.abs() < 0.9999 {
        return Err(invalid("bund", "the shoulder must be perpendicular to the shaft axis"));
    }
    let u = scale(axis, c.signum());
    let s = add(origin, scale(axis, dot(sub(v3(&sh["point"], "bund")?, origin), axis)));

    let cp = v3(&cyl["point"], "welle")?;
    let on = run("inspect.classify_points", json!({ "body": body, "points": [cp], "face": cyl["name"] }))?;
    let normal = v3(&on["results"][0]["normal"], "welle")?;
    let rel = sub(cp, origin);
    let radial = sub(rel, scale(axis, dot(rel, axis)));
    if dot(normal, radial) < 0.0 {
        return Err(invalid("welle", "DIN 509 is implemented for shafts only: select an external face"));
    }

    let d = 2.0 * radius;
    let form_f = match p["form"].as_str().unwrap_or("E") {
        "E" => false,
        "F" => true,
        _ => return Err(invalid("form", "E or F")),
    };
    let erhoeht = match p["beanspruchung"].as_str().unwrap_or("normal") {
        "normal" => false,
        "erhoeht" => true,
        _ => return Err(invalid("beanspruchung", "normal or erhoeht")),
    };
    let tabelle: &[[f64; 7]] = if erhoeht { &DIN509_ERHOEHT } else { &DIN509_NORMAL };
    let passend: Vec<&[f64; 7]> = tabelle.iter().filter(|z| d > z[0] + 1e-6 && d <= z[1] + 1e-6).collect();
    if passend.is_empty() {
        return Err(invalid(
            "beanspruchung",
            format!("there is no DIN 509 undercut for Ø {} at this loading", fmt(d)),
        ));
    }
    let row = match p["radius"].as_str().unwrap_or("auto") {
        "auto" => passend[0],
        t => {
            let rw: f64 = t.parse().map_err(|e| invalid("radius", e))?;
            passend.iter().find(|z| (z[2] - rw).abs() < 1e-6).copied().ok_or_else(|| {
                let m: Vec<String> = passend.iter().map(|z| fmt(z[2])).collect();
                invalid("radius", format!("r = {t} does not fit Ø {}; possible: {}", fmt(d), m.join(", ")))
            })?
        }
    };
    let (r, t1, f, g_tab) = (row[2], row[3], row[4], row[5]);
    let t2 = if form_f { row[6] } else { 0.0 };
    let form = if form_f { "F" } else { "E" };

    let tan15 = 15f64.to_radians().tan();
    let tan8 = 8f64.to_radians().tan();
    let (s8, c8) = 8f64.to_radians().sin_cos();
    let rr = radius;
    let b = rr - t1;
    let (cx, cy) = (r - t2, b + r);
    let xk = f - t1 / tan15;
    if xk < cx + 0.01 {
        return Err(invalid("radius", "the undercut is too narrow for the radius"));
    }
    let ue = t1.max(0.2);
    let fe = f + ue / tan15;
    let punkt = |w: f64| [cx + r * w.to_radians().cos(), cy + r * w.to_radians().sin()];
    let (tx, ty) = (cx - r * c8, cy + r * s8);
    let oben = if form_f { ty - tx / tan8 } else { cy };

    let e = senkrecht(axis);
    let at = |a: f64, q: f64| add(add(s, scale(u, a)), scale(e, q));
    let probe = run(
        "inspect.classify_points",
        json!({ "body": body, "points": [at(-(t2 + 0.05), oben + 0.05), at(f + 0.05, rr * 0.5)] }),
    )?;
    if probe["results"][0]["class"] != "inside" {
        return Err(invalid(
            "bund",
            format!(
                "the shoulder must reach at least Ø {} and be thicker than {} mm",
                fmt(2.0 * oben + 0.1),
                fmt(t2 + 0.05)
            ),
        ));
    }
    if probe["results"][1]["class"] != "inside" {
        return Err(invalid("welle", format!("the shaft is shorter than the undercut (f = {} mm)", fmt(f))));
    }

    let name = free_name(
        &format!("Undercut DIN 509-{form} {}x{}", fmt(r), fmt(t1)),
        &["", " Sketch", " Fillet", " Fillet Sketch"],
    )?;
    let profil = |titel: &str, linie: Value, bogen: Value, op: &str| -> Result<Value, PluginError> {
        let sk = run(
            "sketch.create",
            json!({ "plane": { "origin": s, "x_dir": u, "y_dir": e }, "name": format!("{titel} Sketch") }),
        )?;
        run("sketch.line", json!({ "points": linie }))?;
        run("sketch.arc.three_point", bogen)?;
        run("sketch.finish", json!({}))?;
        run(
            "solid.revolve",
            json!({ "sketch": sk["sketch"], "axis": { "type": "sketch_axis", "axis": "x" },
                "operation": op, "targets": [body], "name": titel }),
        )
    };

    let mut features = Vec::new();
    if form_f {
        features.push(
            profil(
                &name,
                json!([[cx, b], [xk, b], [fe, rr + ue], [fe, oben], [0.0, oben], [tx, ty]]),
                json!({ "start": [tx, ty], "through": punkt(221.0), "end": [cx, b] }),
                "cut",
            )?["feature"]
                .clone(),
        );
    } else if r > t1 {
        // The radius tangent to the shoulder rises above the shaft Ø: fillet on top (join), cut below
        let xa = cx - (r * r - (r - t1) * (r - t1)).sqrt();
        let wa = (rr - cy).atan2(xa - cx).to_degrees().rem_euclid(360.0);
        let (dl, sl) = (t1 / 2.0, 0.05);
        features.push(
            profil(
                &format!("{name} Fillet"),
                json!([[xa, rr], [xa, rr - dl], [-sl, rr - dl], [-sl, cy], [0.0, cy]]),
                json!({ "start": [0.0, cy], "through": punkt((180.0 + wa) / 2.0), "end": [xa, rr] }),
                "join",
            )?["feature"]
                .clone(),
        );
        features.push(
            profil(
                &name,
                json!([[cx, b], [xk, b], [fe, rr + ue], [xa, rr + ue], [xa, rr]]),
                json!({ "start": [xa, rr], "through": punkt((wa + 270.0) / 2.0), "end": [cx, b] }),
                "cut",
            )?["feature"]
                .clone(),
        );
    } else {
        features.push(
            profil(
                &name,
                json!([[cx, b], [xk, b], [fe, rr + ue], [0.0, rr + ue], [0.0, cy]]),
                json!({ "start": [0.0, cy], "through": punkt(225.0), "end": [cx, b] }),
                "cut",
            )?["feature"]
                .clone(),
        );
    }

    Ok(json!({
        "features": features, "name": name, "form": form,
        "beanspruchung": if erhoeht { "erhoeht" } else { "normal" },
        "d1": d, "r": r, "t1": t1, "f": f, "t2": t2,
        "g": if form_f { Value::from(oben - b) } else { Value::Null },
        "g_tabelle": if form_f { Value::from(g_tab) } else { Value::Null }
    }))
}

/// Nominal diameter and pitch from the Ø of the selected face.
/// A tapped hole may be modelled with the nominal Ø or the tap drill Ø (D - 1.0825 P to D - P).
fn durchmesser(df: f64, innen: bool, steigung: &str, bohrung: &str) -> Result<(f64, f64), PluginError> {
    let nah = |a: f64, b: f64| (a - b).abs() < 0.05;
    let regel_d = |d: f64| REGEL.iter().find(|x| nah(x.0, d)).map(|x| x.1);
    // 1e-6: a Ø exactly on a limit (M8: 6.8) must not drop out through floating-point rounding
    let ist_kernloch = |dn: f64, pn: f64| {
        df > dn - 1.0825 * pn - 0.05 - 1e-6 && df < dn - pn + 0.05 + 1e-6
    };
    let manuell = match steigung {
        "auto" => None,
        t => Some(t.parse::<f64>().map_err(|e| invalid("steigung", e))?),
    };
    let kern = innen
        && match bohrung {
            "nenn" => false,
            "kern" => true,
            _ => {
                regel_d(df).is_none()
                    && REGEL.iter().any(|x| ist_kernloch(x.0, manuell.unwrap_or(x.1)))
            }
        };
    if !kern {
        let pitch = match manuell {
            Some(p) => p,
            None => regel_d(df).ok_or_else(|| {
                invalid("steigung", format!("Ø {} is not a coarse thread size, select the pitch", fmt(df)))
            })?,
        };
        return Ok((df, pitch));
    }
    match manuell {
        // Fine thread: round the nominal Ø to 0.1 mm (below 5 mm) or 0.5 mm
        Some(p) => {
            let raster = if df < 5.0 { 10.0 } else { 2.0 };
            Ok((((df + 1.04 * p) * raster).round() / raster, p))
        }
        None => REGEL
            .iter()
            .find(|x| ist_kernloch(x.0, x.1))
            .copied()
            .ok_or_else(|| {
                invalid("steigung", format!("Ø {} does not match any coarse thread tap drill size, select the pitch", fmt(df)))
            }),
    }
}

fn senkrecht(a: V3) -> V3 {
    let w = if a[0].abs() <= a[1].abs() && a[0].abs() <= a[2].abs() {
        [1.0, 0.0, 0.0]
    } else if a[1].abs() <= a[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    unit(cross(a, w))
}

fn pick(p: &Value, key: &str) -> Result<(String, i64), PluginError> {
    let item = &p[key][0];
    let body = item["body"].as_str().ok_or_else(|| invalid(key, "select a face"))?;
    let index = item["index"].as_i64().ok_or_else(|| invalid(key, "select a face"))?;
    Ok((body.to_string(), index))
}

fn face<'a>(faces: &'a Value, index: i64, key: &str) -> Result<&'a Value, PluginError> {
    faces["faces"]
        .as_array()
        .and_then(|f| f.iter().find(|x| x["index"].as_i64() == Some(index)))
        .ok_or_else(|| invalid(key, format!("face {index} not found")))
}

fn v3(v: &Value, key: &str) -> Result<V3, PluginError> {
    Ok([num(&v[0], key)?, num(&v[1], key)?, num(&v[2], key)?])
}

fn num(v: &Value, key: &str) -> Result<f64, PluginError> {
    v.as_f64().ok_or_else(|| invalid(key, "the geometry could not be read"))
}

fn fmt(x: f64) -> String {
    format!("{}", (x * 100.0).round() / 100.0)
}

/// `base`, or `base (2)`, `base (3)`...: SolidCraft refuses two features of the same name (upper and
/// lower case count as the same), so the name must be free with each of the endings `ends`.
fn free_name(base: &str, ends: &[&str]) -> Result<String, PluginError> {
    let design = run("document.inspect", json!({ "timeline": "summary", "bodies": false }))?;
    let taken: Vec<String> = design["timeline"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| f["name"].as_str().map(str::to_lowercase))
        .collect();
    let mut name = base.to_string();
    let mut i = 2;
    while ends.iter().any(|end| taken.contains(&format!("{name}{end}").to_lowercase())) {
        name = format!("{base} ({i})");
        i += 1;
    }
    Ok(name)
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| invalid(command, e))
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

export!(Plugin);