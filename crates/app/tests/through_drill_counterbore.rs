//! DIAGNOSTIC for #6545 (to be replaced by the pinning tests).
use camcraft_app::geometry::import::{parse_model_graded, Format};
use camcraft_app::mcp::Server;
use serde_json::{json, Value};

struct Client {
    server: Server,
    next: i64,
}

impl Client {
    fn new() -> Self {
        Self { server: Server::new(), next: 1 }
    }
    fn call(&mut self, name: &str, args: Value) -> (bool, Value) {
        let id = self.next;
        self.next += 1;
        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } });
        let reply = self.server.handle(&msg).expect("response");
        let result = &reply["result"];
        let is_err = result["isError"] == json!(true);
        let body = if is_err { result["content"][0]["text"].clone() } else { result["structuredContent"].clone() };
        (is_err, body)
    }
    fn ok(&mut self, name: &str, args: Value) -> Value {
        let (err, body) = self.call(name, args);
        assert!(!err, "{name} refused: {body}");
        body
    }
}

fn plate() -> String {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/models/plate/interface_plate_y.step").to_string_lossy().into_owned()
}

#[test]
fn diag_hole_polygon() {
    let bytes = std::fs::read(plate()).expect("plate");
    let g = parse_model_graded(&bytes, Format::Step).expect("import");
    println!("notes {:?}", g.notes);
    for (cx, cy, name) in [(6.0, 20.0, "d5.5+cb"), (6.0, 111.0, "d8")] {
        let mut rs: Vec<f64> = Vec::new();
        for t in g.mesh.facets.iter() {
            for p in [t.a, t.b, t.c] {
                let r = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt();
                if r < 3.0 && name == "d5.5+cb" && p.z > 8.3 && p.z < 15.0 { rs.push(r); }
                if r > 3.5 && r < 4.6 && name == "d8" { rs.push(r); }
            }
        }
        rs.sort_by(|a, b| a.total_cmp(b));
        let mut uniq: Vec<(i64, i64)> = Vec::new();
        for t in g.mesh.facets.iter() { for p in [t.a, t.b, t.c] { let r = ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt(); if name == "d5.5+cb" && r < 3.0 && p.z > 8.3 && p.z < 15.0 { let k = ((p.x * 1e5).round() as i64, (p.y * 1e5).round() as i64); if !uniq.contains(&k) { uniq.push(k); } } } }
        println!("{name}: distinct wall vertices {}", uniq.len());
        println!("{name}: n={} min {:?} max {:?}", rs.len(), rs.first(), rs.last());
    }
}

fn run(radius: (f64, f64), diameter_tool: &str, tag: &str) {
    let mut c = Client::new();
    c.ok("import_model", json!({ "path": plate(), "name": "part" }));
    c.ok("set_stock", json!({ "from_model": "part" }));
    let cat = c.ok("list_tool_catalog", json!({}));
    let base = cat["tools"].as_array().unwrap().iter().find(|t| t["name"] == diameter_tool).unwrap()["definition"].clone();
    let mut d = base;
    d["flute_len"] = json!(30.0);
    c.ok("add_tool", json!({ "definition": d, "name": "DR" }));
    c.ok("add_operation", json!({ "kind": "Drill", "name": "D", "tool": "DR", "source": "part" }));
    let det = c.ok("detect_holes", json!({ "name": "D" }));
    println!("{tag} detect keys: {}", det.to_string().chars().take(300).collect::<String>());
    let job = c.ok("get_job", json!({}));
    let all = find_holes(&job).expect("job holes");
    let keep: Vec<Value> = all.as_array().expect("holes").iter().filter(|h| { let r = h["radius"].as_f64().unwrap_or(0.0); r >= radius.0 && r <= radius.1 }).cloned().collect();
    println!("{tag} kept {} of {}", keep.len(), all.as_array().map_or(0, Vec::len));
    c.ok("edit_operation", json!({ "name": "D", "params": { "holes": keep } }));
    let (e, g) = c.call("generate", json!({ "name": "D" }));
    println!("{tag} generate err={e}: {}", g.to_string().chars().take(600).collect::<String>());
    let v = c.ok("verify", json!({}));
    println!("{tag} gate {}", v["gate"]);
}

#[test]
fn diag_drill_55() { run((2.6, 2.9), "DR-0550", "d55"); }

#[test]
fn diag_drill_8_plain() { run((3.9, 4.1), "DR-0850", "d8"); }
#[test]
fn diag_drill_68() { run((3.2, 3.5), "DR-0680", "d68"); }

fn find_holes(v: &Value) -> Option<Value> {
    match v {
        Value::Object(m) => m.get("holes").filter(|h| h.is_array()).cloned().or_else(|| m.values().find_map(find_holes)),
        Value::Array(a) => a.iter().find_map(find_holes),
        _ => None,
    }
}
