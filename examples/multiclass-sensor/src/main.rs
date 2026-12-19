//! Three independent public binary graphs plus a host-side decision rule.
mod features;
mod fixture;
use fixture::{examples, fixed, outcome, Example, BANDS};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Error, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const PIN: &str = "c0cdd6fe7c17f93165c9657581fdf83c4ece76beca9486f36c9a8ae33753e103";
const TEMPLATE: &str = include_str!("../../windows-cpu-starter/sample/workflow.json");

fn check(ok: bool, msg: &str) -> Result<()> {
    if !ok {
        return Err(Error::other(msg).into());
    }
    Ok(())
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn identify(obj: &mut Value) {
    obj.as_object_mut().unwrap().remove("identity_sha256");
    obj["identity_sha256"] = json!(sha(obj.to_string().as_bytes()));
}
fn hex(value: i64) -> String {
    format!("{:016x}", value.swap_bytes())
}
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}
fn path_text(p: &Path) -> Result<&str> {
    p.to_str().ok_or_else(|| "UTF-8 path required".into())
}

struct Graph {
    dir: PathBuf,
    band: usize,
    request: Value,
    receipt: Value,
}

impl Graph {
    fn new(root: &Path, band: usize, train: &[Example], dev: &[Example]) -> Result<Self> {
        let dir = root.join(BANDS[band]).canonicalize()?;
        check(
            dir.parent() == Some(root) && fs::read_dir(&dir)?.next().is_none(),
            "Expected fresh private band directory",
        )?;
        let mut q: Value = serde_json::from_str(TEMPLATE)?;
        let name = BANDS[band];
        let identity = sha(format!("synthetic-vibration-v1-{name}").as_bytes());
        q["workspace"] = json!(path_text(&dir)?);
        q["dataset_version"] = json!("synthetic-vibration-v1");
        q["roles"]["target_label"] = json!(name);
        q["roles"]["reference_label"] = json!("other-tone");
        q["roles"]["physical_role"] = json!(identity);
        q["eso"]["target_identity"] = json!(identity);
        q["eso"]["application_plan_identity"] =
            json!(sha(format!("one-versus-rest-{name}-v1").as_bytes()));
        let head = &mut q["heads"][0];
        let plan = &mut head["plan"];
        plan["sensor"]["channel"] = json!("synthetic-vibration");
        plan["sensor"]["identity"] = json!(identity);
        plan["representation"]["source_implementation"] = json!(sha(include_bytes!("features.rs")));
        plan["feature_order"] = json!([format!("{name}-level")]);
        identify(plan);
        for (split, data) in [("TRAIN", train), ("DEVELOPMENT", dev)] {
            let rows: Vec<_> = data
                .iter()
                .map(|e| {
                    json!({
                        "eligible":true, "input_hex":hex(e.levels[band]),"origin_id":e.id,
                        "role":if e.truth==1<<band {"TARGET"}else{"REFERENCE"},
                        "row_id":format!("{}-w000",e.id)
                    })
                })
                .collect();
            let mut batch = json!({"head_plan":head["plan"]["identity_sha256"],"rows":rows,
            "schema_version":"bittrace.forge.head_source_batch.v1","sensor":identity,"split_class":split});
            identify(&mut batch);
            let key = split.to_lowercase();
            let file = dir.join(format!("{key}.json"));
            let bytes = serde_json::to_vec(&batch)?;
            save(&file, &bytes)?;
            head[format!("{key}_file")] = json!({"file":path_text(&file)?,"sha256":sha(&bytes)});
        }
        save(&dir.join("workflow-request.json"), &serde_json::to_vec(&q)?)?;
        Ok(Self {
            dir,
            band,
            request: q,
            receipt: Value::Null,
        })
    }
    fn invoke(&self, exe: &Path, verb: &str, file: &str) -> Result<Value> {
        let result = Command::new(exe)
            .current_dir(&self.dir)
            .arg(verb)
            .env("FORGE_EXECUTION_REQUEST_BYTES", "1048576")
            .stdin(Stdio::from(fs::File::open(self.dir.join(file))?))
            .output()?;
        save(
            &self.dir.join(format!("{verb}-response.json")),
            &result.stdout,
        )?;
        if !result.stderr.is_empty() {
            save(&self.dir.join(format!("{verb}-stderr.txt")), &result.stderr)?;
        }
        check(
            result.status.success(),
            &format!(
                "{verb} failed. See the response under {}",
                self.dir.display()
            ),
        )?;
        Ok(serde_json::from_slice(&result.stdout)?)
    }
    fn train(&mut self, exe: &Path) -> Result<()> {
        let request = "workflow-request.json";
        check(
            self.invoke(exe, "workflow-validate", request)?["valid"] == true,
            "Validation failed",
        )?;
        check(
            self.invoke(exe, "workflow-size", request)?["known_reservations_sufficient"] == true,
            "Insufficient reservations",
        )?;
        self.receipt = self.invoke(exe, "workflow-run", request)?;
        let f = &self.receipt;
        let stages = f["completed_stages"].as_array().ok_or("Missing stages")?;
        let expected = ["HEAD", "FOUNDRY_COLUMN", "CANONICAL_LESO", "LESO_TERMINAL"];
        check(
            f["state"] == "COMPLETED"
                && stages.len() == 4
                && stages.iter().zip(expected).all(|(s, id)| s["stage"] == id),
            "Expected four completed stages",
        )?;
        check(
            f["head_models"].as_array().is_some_and(|a| a.len() == 1),
            "Expected one head",
        )?;
        for stage in stages {
            check(
                stage["outcome"]["state"] == "COMPLETED"
                    && stage["outcome"]["model_sha256"] == stage["model"]["sha256"],
                "Stage incomplete or model digest disagrees with receipt",
            )?;
            self.model(&stage["model"])?;
        }
        check(
            stages[0]["model"] == f["head_models"][0] && stages[3]["model"] == f["terminal_model"],
            "Export references differ from verified stages",
        )?;
        println!("{}: four stages complete", BANDS[self.band]);
        Ok(())
    }
    fn model(&self, r: &Value) -> Result<Value> {
        let path = Path::new(r["file"].as_str().ok_or("Missing model path")?).canonicalize()?;
        check(path.starts_with(&self.dir), "Model outside private run")?;
        let bytes = fs::read(&path)?;
        check(r["sha256"] == sha(&bytes), "Model digest mismatch")?;
        Ok(serde_json::from_slice(&bytes)?)
    }
    fn replay(&self, exe: &Path, test: &[Example]) -> Result<Vec<bool>> {
        let dir = self.dir.join("export");
        let rows: Vec<_> = test
            .iter()
            .map(|e| json!({"inputs_hex":[hex(e.levels[self.band])]}))
            .collect();
        let request = json!({
            "heads":[self.model(&self.receipt["head_models"][0])?],
            "model":self.model(&self.receipt["terminal_model"])?,
            "output_directory":path_text(&dir)?,
            "parity_input":{"rows":rows},
            "resources":self.request["eso"]["resources"],
            "schema_version":"bittrace.forge.graph_export_request.v1"
        });
        save(
            &self.dir.join("export-request.json"),
            &serde_json::to_vec(&request)?,
        )?;
        check(
            self.invoke(exe, "export-model", "export-request.json")?["status"] == "EXPORT_COMPLETE",
            "Incomplete graph export",
        )?;
        let results: Value =
            serde_json::from_slice(&fs::read(dir.join("vectors/core-results.json"))?)?;
        decisions(&results, test.len())
    }
}

fn decisions(results: &Value, n: usize) -> Result<Vec<bool>> {
    let rows = results["rows"].as_array().ok_or("Missing reference rows")?;
    check(
        results["fitting_count"] == 0 && rows.len() == n,
        "Refit or row count mismatch",
    )?;
    rows.iter()
        .map(|r| {
            let inner = r["rows"].as_array().ok_or("Missing decision")?;
            check(inner.len() == 1, "Unexpected decision count")?;
            match inner[0]["terminal"]["decision"].as_str() {
                Some("TARGET") => Ok(true),
                Some("REFERENCE") => Ok(false),
                _ => Err("Unsupported terminal decision".into()),
            }
        })
        .collect()
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    check(
        args.len() == 3 && (args[2] == "report" || args[2] == "strict"),
        "Use Start-Multiclass.ps1 -ForgeExe <path> [-StrictMasks]",
    )?;
    let strict = args[2] == "strict";
    let exe = Path::new(&args[0]).canonicalize()?;
    let root = Path::new(&args[1]).canonicalize()?;
    check(
        sha(&fs::read(&exe)?) == PIN,
        "Expected Forge Windows CPU v1.0.1",
    )?;
    let train = examples("TRAIN");
    let dev = examples("DEVELOPMENT");
    let mut graphs = Vec::new();
    for i in 0..BANDS.len() {
        let mut g = Graph::new(&root, i, &train, &dev)?;
        g.train(&exe)?;
        graphs.push(g);
    }
    // All three native fits have finished. Only signal-derived levels enter parity inputs.
    let test = examples("TEST");
    check(
        (train.len(), dev.len(), test.len()) == (48, 24, 14),
        "Unexpected fixture split sizes",
    )?;
    check(
        fixture::distinct_sources(train.iter().chain(&dev).chain(&test)),
        "Repeated origin or waveform in the fixture",
    )?;
    println!("Post-fit check: 86 distinct origins and waveforms across all three splits.");
    let mut predictions = vec![0u8; test.len()];
    for g in graphs {
        for (mask, hit) in predictions.iter_mut().zip(g.replay(&exe, &test)?) {
            if hit {
                *mask |= 1 << g.band;
            }
        }
    }
    let mut correct = 0;
    let mut rule_correct = 0;
    let mut log = vec![];
    for (e, mask) in test.iter().zip(predictions) {
        let rule = fixed(e.levels);
        correct += usize::from(mask == e.truth);
        rule_correct += usize::from(rule == e.truth);
        println!(
            "{}  {:?}  expected={}({})  rule={}({})  Forge={}({}){}",
            e.id,
            e.levels,
            outcome(e.truth),
            e.truth,
            outcome(rule),
            rule,
            outcome(mask),
            mask,
            if mask != e.truth || rule != e.truth {
                "  MISMATCH"
            } else {
                ""
            }
        );
        log.push(
            json!({"id":e.id,"levels":e.levels,"mismatch":mask!=e.truth || rule!=e.truth,"expected_mask":e.truth,"expected":outcome(e.truth),
            "fixed_mask":rule,"fixed":outcome(rule),"forge_mask":mask,"forge":outcome(mask)}),
        );
    }
    let result = json!({"bands":BANDS,"native_graphs":3,"completed_stages":12,"train_per_graph":48,
        "development_per_graph":24,"test_windows":test.len(),"refits":0,"forge_correct":correct,
        "fixed_correct":rule_correct,"strict_masks":strict,"rows":log,"scope":"Synthetic native reference decisions only"});
    save(
        &root.join("result.json"),
        &serde_json::to_vec_pretty(&result)?,
    )?;
    println!("Pipeline complete: 3 native binary graphs, 12 stages, 0 refits.");
    let n = test.len();
    println!("Exact masks: Forge {correct}/{n}, fixed rule {rule_correct}/{n}.");
    if correct != n {
        println!(
            "CHECK: {} Forge mismatch(es). Inspect the marked rows in result.json.",
            n - correct
        );
    }
    check(
        rule_correct == n,
        "Fixed rule disagrees with fixture. Check result.json.",
    )?;
    check(
        !strict || correct == n,
        "Strict mask comparison failed. Check result.json.",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encoding() {
        assert_eq!(hex(1000), "e803000000000000");
        assert_eq!(hex(-1), "ffffffffffffffff");
    }
    #[test]
    fn refuse_bad_references() {
        let mut v =
            json!({"fitting_count":0,"rows":[{"rows":[{"terminal":{"decision":"TARGET"}}]}]});
        assert_eq!(decisions(&v, 1).unwrap(), [true]);
        assert!(decisions(&v, 2).is_err());
        v["fitting_count"] = json!(1);
        assert!(decisions(&v, 1).is_err());
        v["fitting_count"] = json!(0);
        v["rows"][0]["rows"][0]["terminal"]["decision"] = json!("BAD");
        assert!(decisions(&v, 1).is_err());
    }
}
