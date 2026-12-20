//! Replay one ordered stream from stdin. See the component README for the format.
//! Only this host example needs std. It never opens a network connection.
use forge_quiet::{Evidence, Kind, Quiet, Rule};
use std::io::{self, BufRead, Write};

fn rule(token: &str) -> Result<Rule, String> {
    let count_first = token.ends_with('+');
    let counts: Vec<u8> = token
        .strip_suffix('+')
        .unwrap_or(token)
        .split('/')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| format!("invalid rule {token}"))?;
    let mut r = match *counts.as_slice() {
        [normal] => Rule::new(normal),
        [normal, support, conflict] => Rule::new(normal).with_transition(support, conflict),
        _ => return Err(format!("invalid rule {token}")),
    };
    r.first_is_event = count_first;
    Ok(r)
}

fn parse(token: &str, n: usize) -> Result<Evidence, &'static str> {
    let label = |s: &str| s.parse::<u8>().map_err(|_| "invalid label");
    if token == "?" {
        Ok(Evidence::Uncertain)
    } else if let Some(mask) = token.strip_prefix("m=") {
        Evidence::exclusive_mask(mask.parse().map_err(|_| "invalid decimal mask")?, n)
            .map_err(|_| "mask outside label range")
    } else if let Some((a, b)) = token.split_once('>') {
        Ok(Evidence::Cue {
            from: label(a)?,
            to: label(b)?,
        })
    } else {
        Ok(Evidence::State(label(token)?))
    }
}

fn replay(args: &[String], input: impl BufRead, mut out: impl Write) -> Result<(), String> {
    if args.len() < 3 {
        return Err("usage: replay EXPIRY MAX_GAP RULE [RULE ...]".into());
    }
    let expiry = args[0].parse().map_err(|_| "invalid expiry")?;
    let max_gap = args[1].parse().map_err(|_| "invalid maximum gap")?;
    let rules = args[2..]
        .iter()
        .map(|s| rule(s))
        .collect::<Result<Vec<_>, _>>()?;
    let mut q = Quiet::new(&rules, expiry, max_gap).map_err(|e| format!("{e:?}"))?;
    let ioerr = |e: io::Error| e.to_string();
    writeln!(out, "time,input,live,pending,seen,need,event").map_err(ioerr)?;
    let mut any = false;
    for (i, s) in input.lines().enumerate() {
        let line = s.map_err(ioerr)?;
        let fields = line.split('#').next().unwrap_or("").trim();
        if fields.is_empty() {
            continue;
        }
        let bad = |msg: &str| format!("line {}: {msg}", i + 1);
        let mut fields = fields.split_whitespace();
        let at = fields
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| bad("invalid time"))?;
        let token = fields.next().ok_or_else(|| bad("missing observation"))?;
        if fields.next().is_some() {
            return Err(bad("expected time and one observation"));
        }
        let e = parse(token, rules.len()).map_err(bad)?;
        let update = q.push(at, e).map_err(|v| bad(&format!("{v:?}")))?;
        let live = update.live.map(|id| id.to_string()).unwrap_or_default();
        let vote = q
            .pending()
            .map(|p| format!("{},{},{}", p.label, p.seen, p.needed))
            .unwrap_or_else(|| ",,".into());
        let event = match update.event.map(|v| v.kind) {
            Some(Kind::Initial) => "initial",
            Some(Kind::Change) => "change",
            None => "",
        };
        writeln!(out, "{at},{token},{live},{vote},{event}").map_err(ioerr)?;
        any = true;
    }
    if !any {
        return Err("no observations".into());
    }
    Ok(())
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Err(e) = replay(&args, io::stdin().lock(), io::stdout().lock()) {
        eprintln!("{e}. Discard any partial output.");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(data: &str) -> Result<String, String> {
        let args = ["4", "150", "2", "3/1/4+"].map(String::from);
        let mut output = vec![];
        replay(&args, data.as_bytes(), &mut output)?;
        Ok(String::from_utf8(output).unwrap())
    }
    #[test]
    fn shared_stream() {
        let s = run("# small example\n0 0\n100 m=1\n200 0>1\n300 1\n400 ?\n").unwrap();
        assert_eq!(s,"time,input,live,pending,seen,need,event\n0,0,,0,1,2,\n100,m=1,0,,,,initial\n200,0>1,0,,,,\n300,1,1,,,,change\n400,?,1,,,,\n");
        assert!(run("0 1\n1 1\n2 1").unwrap().ends_with("2,1,1,,,,change\n"));
    }
    #[test]
    fn invalid_streams_fail() {
        for text in [
            "", "0", "a 1", "0 0 1", "0 2", "1 1\n1 1", "5 0>0", "5 m=4", "0 0>3", "1 1\n0 0",
        ] {
            assert!(run(text).is_err(), "{text}");
        }
    }
}
