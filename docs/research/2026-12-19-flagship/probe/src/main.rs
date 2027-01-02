//! flagship-probe <manifest.json> <label> <seed_from> <seed_to> <days> <window> [module.param=INT|module.param=s:TEXT ...]
//! Prints CSV: one row per seed per window, with end-of-window state and in-window flows.
//! Independently re-checks goods and money conservation from the event log.

use econlab_kernel::{Change, EntityId, Status, Value, World};
use econlab_model::{Manifest, Model};
use std::collections::BTreeMap;

fn int(w: &World, id: EntityId, p: &str) -> i64 {
    match w.property(id, p) {
        Ok(Value::Integer(n)) => n,
        _ => 0,
    }
}

fn gini(v: &mut Vec<i64>) -> f64 {
    if v.is_empty() { return f64::NAN; }
    v.sort_unstable();
    let n = v.len() as f64;
    let total: f64 = v.iter().map(|&x| x as f64).sum();
    if total == 0.0 { return f64::NAN; }
    let w: f64 = v.iter().enumerate().map(|(i, &x)| (i as f64 + 1.0) * x as f64).sum();
    (2.0 * w - (n + 1.0) * total) / (n * total)
}

fn pct(v: &[i64], p: usize) -> i64 {
    if v.is_empty() { return 0; }
    let n = v.len();
    v[((p * n).div_ceil(100)).clamp(1, n) - 1]
}

const FLOWS: [&str; 28] = [
    "labour_supplied", "labour_hired", "labour_unemployed", "labour_idle_firm",
    "bread_made", "bread_sold", "bread_eaten", "capital_built", "capital_worn",
    "wage_bill", "sales_revenue", "dividends_hh", "dividends_state", "money_issued",
    "bequest_state", "close_to_hh", "close_to_state", "foundings", "closures",
    "births", "deaths", "hh_founded", "hh_closed", "unmet", "need", "hungry_hh_days",
    "unmet_noworker", "need_noworker",
];

/// Columns appended after `FLOWS`: the lender's books over the window (0 with no lender). `equity`
/// is loans less the lender's issued net of destroyed; `equity_check` is equity less its starting
/// equity and every change the events account for (interest paid, arrears paid at a closure, less
/// dividends and written-off principal), so it is 0 if the events tell the whole story. `asked` is
/// the sum over the window's days of the requests the bank recorded at lending time (the `asked`
/// property, from `ask` events), so `lent` / `asked` is a daily fill rate.
const CREDIT: [&str; 12] = [
    "loans", "lent", "interest", "repaid", "dividends_lender", "equity", "equity_check",
    "in_arrears", "resolve_paid", "write_off_principal", "write_off_arrears", "asked",
];

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&a[1]).expect("manifest");
    let label = &a[2];
    let (s0, s1): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let days: u64 = a[5].parse().unwrap();
    let window: u64 = a[6].parse().unwrap();
    let overrides: Vec<(String, String, Value)> = a[7..]
        .iter()
        .map(|o| {
            let (k, v) = o.split_once('=').unwrap();
            let (m, p) = k.split_once('.').unwrap();
            let v = match v.strip_prefix("s:") {
                Some(s) => Value::String(s.to_string()),
                None => Value::Integer(v.parse().unwrap()),
            };
            (m.to_string(), p.to_string(), v)
        })
        .collect();
    let catalogue = econlab_mechanisms::catalogue();
    let mut header = vec![
        "label", "seed", "tick", "persons", "children", "adults", "elders", "households",
        "hh_noworker", "bakeries", "owner_hh", "ownerless_bakeries", "bread_stock",
        "bread_hh", "bread_bakery", "capital", "capital_state", "money_hh", "money_bakery",
        "money_state", "issued", "destroyed", "money_check", "wage_mean", "wage_p10",
        "wage_p50", "wage_p90", "price_mean", "price_min", "price_p50", "price_max",
        "price_sd", "hh_money_gini", "hh_money_top10", "hh_money_bottom50", "hh_money_p50",
        "reserve_mean", "alarm_share", "expected_shortfall_mean", "bread_resid", "capital_resid",
        "capital_gini",
    ];
    header.extend(FLOWS);
    header.extend(CREDIT);
    println!("{}", header.join(","));
    for seed in s0..=s1 {
        let mut manifest = Manifest::from_text(&text).expect("manifest text");
        manifest.seed = seed;
        for (m, p, v) in &overrides {
            let used = manifest.modules.iter_mut().find(|u| &u.id == m).expect("module used");
            match used.parameters.iter_mut().find(|(n, _)| n == p) {
                Some(slot) => slot.1 = v.clone(),
                None => used.parameters.push((p.clone(), v.clone())),
            }
        }
        let mut model = Model::start(manifest, &catalogue).expect("starts");
        let stock_of = |w: &World, r: &str| {
            let f = w.stock_flow(r).unwrap();
            f.inflows - f.outflows
        };
        let mut flows: BTreeMap<&str, i64> = BTreeMap::new();
        let (mut bread0, mut capital0) = (stock_of(model.world(), "bread"), stock_of(model.world(), "capital"));
        let year = 360i64;
        let lender_equity = |w: &World| {
            let lender = w.living("lender").next()?;
            let loans: i64 = w.living("loan").map(|c| int(w, c, "principal")).sum();
            Some((loans, loans - (int(w, lender, "issued") - int(w, lender, "destroyed"))))
        };
        let equity0 = lender_equity(model.world()).map_or(0, |(_, equity)| equity);
        let mut explained = 0i64;
        // Each bakery's request as the bank last recorded it (from `ask` events); unchanged
        // bakeries keep it. Entries of ended bakeries go after the tick they were counted in.
        let mut asked_now: BTreeMap<EntityId, i64> = BTreeMap::new();
        for tick in 1..=days {
            if let Err(e) = model.step() {
                eprintln!("{label} seed {seed} stopped at tick {tick}: {e}");
                break;
            }
            let events = model.take_events();
            let w = model.world();
            let ty = |id: EntityId| w.type_name(id).unwrap_or("?").to_string();
            for ev in &events {
                let kind = ev.info.kind.as_str();
                match kind {
                    "found" => *flows.entry("foundings").or_default() += 1,
                    "close" => *flows.entry("closures").or_default() += 1,
                    "birth" => *flows.entry("births").or_default() += 1,
                    "leave" => *flows.entry("hh_founded").or_default() += 1,
                    _ => {}
                }
                for ch in &ev.changes {
                    if let Change::Property { entity, name, after: Value::Integer(x), .. } = ch {
                        if kind == "ask" && name == "asked" {
                            asked_now.insert(*entity, *x);
                        }
                    }
                    if let Change::Property { name, before: Value::Integer(b), after: Value::Integer(x), .. } = ch {
                        let k = match (kind, name.as_str()) {
                            ("lend", "money") => "lent",
                            ("interest", "money") => "interest",
                            ("repay", "money") => "repaid",
                            ("dividend", "money") => "dividends_lender",
                            ("resolve", "money") => "resolve_paid",
                            ("resolve", "arrears") => "resolve_arrears",
                            ("write_off", "principal") => "write_off_principal",
                            ("write_off", "arrears") => "write_off_arrears",
                            _ => "",
                        };
                        // Money paid by a borrower falls; what the lender pays out or lends rises.
                        if !k.is_empty() {
                            *flows.entry(k).or_default() += if k == "lent" || k == "dividends_lender" { x - b } else { b - x };
                        }
                    }
                    match ch {
                        Change::Added { entity, resource, amount } if resource == "labour" && ty(*entity) == "household" => {
                            *flows.entry("labour_supplied").or_default() += amount;
                        }
                        Change::Transferred { resource, amount, .. } if kind == "hire" && resource == "labour" => {
                            *flows.entry("labour_hired").or_default() += amount;
                        }
                        Change::Transferred { resource, amount, .. } if kind == "sell" && resource == "bread" => {
                            *flows.entry("bread_sold").or_default() += amount;
                        }
                        Change::Expired { entity, resource, amount } if resource == "labour" => {
                            let k = if ty(*entity) == "household" { "labour_unemployed" } else { "labour_idle_firm" };
                            *flows.entry(k).or_default() += amount;
                        }
                        Change::Transformed { outputs, .. } => {
                            for (r, n) in outputs {
                                if r == "bread" { *flows.entry("bread_made").or_default() += n; }
                                if r == "capital" { *flows.entry("capital_built").or_default() += n; }
                            }
                        }
                        Change::Removed { resource, amount, .. } if resource == "bread" => {
                            *flows.entry("bread_eaten").or_default() += amount;
                        }
                        Change::Removed { resource, amount, .. } if resource == "capital" => {
                            *flows.entry("capital_worn").or_default() += amount;
                        }
                        Change::Status { entity, after: Status::Ended, .. } => {
                            let t = ty(*entity);
                            if t == "person" { *flows.entry("deaths").or_default() += 1; }
                            if t == "household" { *flows.entry("hh_closed").or_default() += 1; }
                        }
                        Change::Property { entity, name, before, after } if name == "money" => {
                            let (Value::Integer(b), Value::Integer(x)) = (before, after) else { continue };
                            let d = x - b;
                            if d <= 0 { continue; }
                            let t = ty(*entity);
                            let k = match (kind, t.as_str()) {
                                ("hire", "household") => "wage_bill",
                                ("sell", "bakery") => "sales_revenue",
                                ("pay", "household") => "dividends_hh",
                                ("pay", "state") => "dividends_state",
                                ("issue", _) => "money_issued",
                                ("death", "state") => "bequest_state",
                                ("close", "household") => "close_to_hh",
                                ("close", "state") => "close_to_state",
                                _ => continue,
                            };
                            *flows.entry(k).or_default() += d;
                        }
                        _ => {}
                    }
                }
            }
            // What bakeries asked the bank for at lending time today, including any that closed
            // later today (0 without `asked`), summed over the window.
            *flows.entry("asked").or_default() += asked_now.values().sum::<i64>();
            asked_now.retain(|&b, _| matches!(w.status(b), Ok(Status::Active)));
            // Daily hunger, read after consumption.
            for id in w.living("household") {
                let (u, n) = (int(w, id, "unmet"), int(w, id, "need_today"));
                *flows.entry("unmet").or_default() += u;
                *flows.entry("need").or_default() += n;
                if u > 0 { *flows.entry("hungry_hh_days").or_default() += 1; }
                if int(w, id, "hours") == 0 {
                    *flows.entry("unmet_noworker").or_default() += u;
                    *flows.entry("need_noworker").or_default() += n;
                }
            }
            if tick % window != 0 { continue; }
            let t = tick as i64;
            let (mut children, mut adults, mut elders, mut persons) = (0, 0, 0, 0);
            for id in w.living("person") {
                persons += 1;
                let age = (t - int(w, id, "born")) / year;
                if age < 20 { children += 1 } else if age < 65 { adults += 1 } else { elders += 1 }
            }
            let hh: Vec<EntityId> = w.living("household").collect();
            let bk: Vec<EntityId> = w.living("bakery").collect();
            let state = w.living("state").next().unwrap();
            let bank = w.living("bank").next().unwrap();
            let mut owners = std::collections::BTreeSet::new();
            let mut ownerless = 0;
            for &b in &bk {
                match w.property(b, "owner") {
                    Ok(Value::Reference(o)) if matches!(w.status(o), Ok(Status::Active)) && w.type_name(o).ok() == Some("household") => { owners.insert(o); }
                    _ => ownerless += 1,
                }
            }
            let sum = |ids: &[EntityId], p: &str| ids.iter().map(|&i| int(w, i, p)).sum::<i64>();
            let stock_sum = |ids: &[EntityId], r: &str| ids.iter().map(|&i| w.stock(i, r).unwrap()).sum::<i64>();
            let (mh, mb, ms) = (sum(&hh, "money"), sum(&bk, "money"), int(w, state, "money"));
            let (iss, des) = (int(w, bank, "issued"), int(w, bank, "destroyed"));
            // With credit the lender issues and destroys money too.
            let (lender_iss, lender_des) = w.living("lender").next().map_or((0, 0), |l| (int(w, l, "issued"), int(w, l, "destroyed")));
            let mut wages: Vec<i64> = hh.iter().map(|&i| int(w, i, "wage")).collect();
            wages.sort_unstable();
            let mut prices: Vec<i64> = bk.iter().map(|&i| int(w, i, "price")).collect();
            prices.sort_unstable();
            let mean = |v: &[i64]| if v.is_empty() { f64::NAN } else { v.iter().sum::<i64>() as f64 / v.len() as f64 };
            let pm = mean(&prices);
            let psd = if prices.is_empty() { f64::NAN } else { (prices.iter().map(|&p| (p as f64 - pm).powi(2)).sum::<f64>() / prices.len() as f64).sqrt() };
            let mut money: Vec<i64> = hh.iter().map(|&i| int(w, i, "money")).collect();
            let g = gini(&mut money);
            let total: i64 = money.iter().sum();
            let n = money.len();
            let top10: i64 = money[n - n / 10..].iter().sum();
            let bottom50: i64 = money[..n / 2].iter().sum();
            let reserves: Vec<i64> = hh.iter().map(|&i| int(w, i, "reserve_own")).collect();
            let alarm = reserves.iter().filter(|&&r| r >= 6).count() as f64 / n as f64;
            let expect: Vec<i64> = hh.iter().map(|&i| int(w, i, "shortfall_expected")).collect();
            let mut caps: Vec<i64> = bk.iter().map(|&i| w.stock(i, "capital").unwrap()).collect();
            let cg = gini(&mut caps);
            let (bread1, capital1) = (stock_of(w, "bread"), stock_of(w, "capital"));
            let f = |k: &str| *flows.get(k).unwrap_or(&0);
            let bread_resid = bread1 - bread0 - (f("bread_made") - f("bread_eaten"));
            let capital_resid = capital1 - capital0 - (f("capital_built") - f("capital_worn"));
            let noworker = hh.iter().filter(|&&i| int(w, i, "hours") == 0).count();
            let mut row: Vec<String> = vec![
                label.clone(), seed.to_string(), t.to_string(), persons.to_string(),
                children.to_string(), adults.to_string(), elders.to_string(), hh.len().to_string(),
                noworker.to_string(), bk.len().to_string(), owners.len().to_string(), ownerless.to_string(),
                bread1.to_string(), stock_sum(&hh, "bread").to_string(), stock_sum(&bk, "bread").to_string(),
                capital1.to_string(), w.stock(state, "capital").unwrap().to_string(),
                mh.to_string(), mb.to_string(), ms.to_string(), iss.to_string(), des.to_string(),
                (mh + mb + ms - (iss + lender_iss - des - lender_des)).to_string(),
                format!("{:.2}", mean(&wages)), pct(&wages, 10).to_string(), pct(&wages, 50).to_string(), pct(&wages, 90).to_string(),
                format!("{:.2}", pm), prices.first().copied().unwrap_or(0).to_string(), pct(&prices, 50).to_string(),
                prices.last().copied().unwrap_or(0).to_string(), format!("{:.2}", psd),
                format!("{:.4}", g), format!("{:.4}", top10 as f64 / total.max(1) as f64),
                format!("{:.4}", bottom50 as f64 / total.max(1) as f64), money[n / 2].to_string(),
                format!("{:.3}", mean(&reserves)), format!("{:.4}", alarm),
                format!("{:.3}", mean(&expect) / 100.0), bread_resid.to_string(), capital_resid.to_string(),
                format!("{:.4}", cg),
            ];
            row.extend(FLOWS.iter().map(|k| f(k).to_string()));
            explained += f("interest") + f("resolve_arrears") - f("dividends_lender") - f("write_off_principal");
            let (loans, equity) = lender_equity(w).unwrap_or((0, 0));
            let in_arrears = w.living("loan").filter(|&c| int(w, c, "arrears") > 0).count();
            let credit = [
                loans, f("lent"), f("interest"), f("repaid"), f("dividends_lender"), equity,
                equity - equity0 - explained, in_arrears as i64, f("resolve_paid"),
                f("write_off_principal"), f("write_off_arrears"), f("asked"),
            ];
            row.extend(credit.iter().map(|n| n.to_string()));
            println!("{}", row.join(","));
            flows.clear();
            bread0 = bread1;
            capital0 = capital1;
        }
    }
}
