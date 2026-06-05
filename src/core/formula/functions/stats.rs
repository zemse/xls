//! Statistical worksheet functions.

use super::{Criteria, Registry, VARIADIC, collect_numbers};
use crate::core::error::CellError;
use crate::core::formula::coerce::to_number;
use crate::core::formula::context::Context;
use crate::core::formula::value::Value;

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub fn register(r: &mut Registry) {
    // Averages
    r.add("AVERAGE", 1, VARIADIC, false, average);
    r.add("AVERAGEA", 1, VARIADIC, false, averagea);
    r.add("AVERAGEIF", 2, 3, false, averageif);
    r.add("AVERAGEIFS", 3, VARIADIC, false, averageifs);

    // Counts
    r.add("COUNT", 1, VARIADIC, false, count);
    r.add("COUNTA", 1, VARIADIC, false, counta);
    r.add("COUNTBLANK", 1, 1, false, countblank);
    r.add("COUNTIF", 2, 2, false, countif);
    r.add("COUNTIFS", 2, VARIADIC, false, countifs);

    // Min / Max
    r.add("MAX", 1, VARIADIC, false, max);
    r.add("MAXA", 1, VARIADIC, false, maxa);
    r.add("MIN", 1, VARIADIC, false, min);
    r.add("MINA", 1, VARIADIC, false, mina);
    r.add("MAXIFS", 3, VARIADIC, false, maxifs);
    r.add("MINIFS", 3, VARIADIC, false, minifs);

    // Order statistics
    r.add("MEDIAN", 1, VARIADIC, false, median);
    r.add("MODE.SNGL", 1, VARIADIC, false, mode_sngl);
    r.add("LARGE", 2, 2, false, large);
    r.add("SMALL", 2, 2, false, small);

    // Rank
    r.add("RANK.EQ", 2, 3, false, rank_eq);
    r.add("RANK.AVG", 2, 3, false, rank_avg);
    r.alias("RANK", "RANK.EQ");

    // Variance / Std dev
    r.add("STDEV.S", 1, VARIADIC, false, stdev_s);
    r.add("STDEV.P", 1, VARIADIC, false, stdev_p);
    r.add("STDEVA", 1, VARIADIC, false, stdeva);
    r.add("STDEVPA", 1, VARIADIC, false, stdevpa);
    r.add("VAR.S", 1, VARIADIC, false, var_s);
    r.add("VAR.P", 1, VARIADIC, false, var_p);
    r.add("VARA", 1, VARIADIC, false, vara);
    r.add("VARPA", 1, VARIADIC, false, varpa);
    r.alias("STDEV", "STDEV.S");
    r.alias("STDEVP", "STDEV.P");
    r.alias("VAR", "VAR.S");
    r.alias("VARP", "VAR.P");

    // Percentile / Quartile
    r.add("PERCENTILE.INC", 2, 2, false, percentile_inc);
    r.add("PERCENTILE.EXC", 2, 2, false, percentile_exc);
    r.alias("PERCENTILE", "PERCENTILE.INC");
    r.add("QUARTILE.INC", 2, 2, false, quartile_inc);
    r.add("QUARTILE.EXC", 2, 2, false, quartile_exc);
    r.alias("QUARTILE", "QUARTILE.INC");
    r.add("PERCENTRANK.INC", 2, 3, false, percentrank_inc);
    r.add("PERCENTRANK.EXC", 2, 3, false, percentrank_exc);
    r.alias("PERCENTRANK", "PERCENTRANK.INC");

    // Correlation / covariance / regression
    r.add("CORREL", 2, 2, false, correl);
    r.add("COVARIANCE.P", 2, 2, false, covariance_p);
    r.add("COVARIANCE.S", 2, 2, false, covariance_s);
    r.add("PEARSON", 2, 2, false, correl); // same as CORREL
    r.add("SLOPE", 2, 2, false, slope);
    r.add("INTERCEPT", 2, 2, false, intercept);
    r.add("RSQ", 2, 2, false, rsq);
    r.add("FORECAST.LINEAR", 3, 3, false, forecast_linear);
    r.alias("FORECAST", "FORECAST.LINEAR");

    // Descriptive
    r.add("DEVSQ", 1, VARIADIC, false, devsq);
    r.add("AVEDEV", 1, VARIADIC, false, avedev);
    r.add("GEOMEAN", 1, VARIADIC, false, geomean);
    r.add("HARMEAN", 1, VARIADIC, false, harmean);
    r.add("TRIMMEAN", 2, 2, false, trimmean);
    r.add("SKEW", 1, VARIADIC, false, skew);
    r.add("KURT", 1, VARIADIC, false, kurt);
    r.add("STANDARDIZE", 3, 3, false, standardize);
    r.add("FISHER", 1, 1, false, fisher);
    r.add("FISHERINV", 1, 1, false, fisherinv);

    // Distributions
    r.add("NORM.DIST", 4, 4, false, norm_dist);
    r.add("NORM.S.DIST", 2, 2, false, norm_s_dist);
    r.add("NORM.INV", 3, 3, false, norm_inv);
    r.add("NORM.S.INV", 1, 1, false, norm_s_inv);
    r.add("BINOM.DIST", 4, 4, false, binom_dist);
    r.add("POISSON.DIST", 3, 3, false, poisson_dist);
    r.add("EXPON.DIST", 3, 3, false, expon_dist);
    r.add("CONFIDENCE.NORM", 3, 3, false, confidence_norm);
    r.add("GAUSS", 1, 1, false, gauss);
    r.add("PHI", 1, 1, false, phi);
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Flatten a value to scalars for criteria-range iteration.
fn flat(ctx: &mut dyn Context, v: &Value) -> Vec<Value> {
    ctx.flatten(v)
}

/// Get scalar from a possible array/ref.
fn single(v: &Value) -> Value {
    match v {
        Value::Array(a) => a.data.first().cloned().unwrap_or(Value::Empty),
        other => other.clone(),
    }
}

fn num(args: &[Value], i: usize) -> Result<f64, CellError> {
    to_number(&args[i])
}

/// Collect all numbers from args, treating Bools as 0/1 (A-variant includes
/// bools in ranges too).
fn collect_a(ctx: &mut dyn Context, args: &[Value]) -> Result<Vec<f64>, CellError> {
    let mut out = Vec::new();
    for arg in args {
        match arg {
            Value::Ref(_) | Value::Array(_) => {
                for v in ctx.flatten(arg) {
                    match v {
                        Value::Number(n) => out.push(n),
                        Value::Bool(b) => out.push(if b { 1.0 } else { 0.0 }),
                        Value::Text(_) => out.push(0.0),
                        Value::Empty => {}
                        Value::Error(e) => return Err(e),
                        _ => {}
                    }
                }
            }
            Value::Number(n) => out.push(*n),
            Value::Bool(b) => out.push(if *b { 1.0 } else { 0.0 }),
            Value::Text(_) => out.push(0.0),
            Value::Empty => {}
            Value::Error(e) => return Err(*e),
        }
    }
    Ok(out)
}

fn variance(data: &[f64], population: bool) -> Result<f64, CellError> {
    let n = data.len();
    if n == 0 {
        return Err(CellError::Div0);
    }
    if !population && n < 2 {
        return Err(CellError::Div0);
    }
    let mean = data.iter().sum::<f64>() / n as f64;
    let ss: f64 = data.iter().map(|x| (x - mean) * (x - mean)).sum();
    let denom = if population { n as f64 } else { (n - 1) as f64 };
    Ok(ss / denom)
}

// ---------------------------------------------------------------------------
// Average family
// ---------------------------------------------------------------------------

fn average(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                Value::Error(CellError::Div0)
            } else {
                Value::Number(ns.iter().sum::<f64>() / ns.len() as f64)
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn averagea(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_a(ctx, args) {
        Ok(ns) => {
            if ns.is_empty() {
                Value::Error(CellError::Div0)
            } else {
                Value::Number(ns.iter().sum::<f64>() / ns.len() as f64)
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn averageif(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let range = flat(ctx, &args[0]);
    let crit = Criteria::parse(&single(&args[1]));
    let avg_range = if args.len() == 3 {
        flat(ctx, &args[2])
    } else {
        range.clone()
    };
    let mut total = 0.0;
    let mut cnt = 0usize;
    for (i, c) in range.iter().enumerate() {
        if crit.matches(c) {
            match avg_range.get(i) {
                Some(Value::Number(x)) => {
                    total += x;
                    cnt += 1;
                }
                Some(Value::Bool(b)) => {
                    total += if *b { 1.0 } else { 0.0 };
                    cnt += 1;
                }
                _ => {}
            }
        }
    }
    if cnt == 0 {
        Value::Error(CellError::Div0)
    } else {
        Value::Number(total / cnt as f64)
    }
}

fn averageifs(ctx: &mut dyn Context, args: &[Value]) -> Value {
    // args: avg_range, (crit_range, crit)+
    if args.len() < 3 || (args.len() - 1) % 2 != 0 {
        return Value::Error(CellError::Value);
    }
    let avg_range = flat(ctx, &args[0]);
    let mut pairs: Vec<(Vec<Value>, Criteria)> = Vec::new();
    let mut i = 1;
    while i + 1 < args.len() {
        let rng = flat(ctx, &args[i]);
        let crit = Criteria::parse(&single(&args[i + 1]));
        pairs.push((rng, crit));
        i += 2;
    }
    let mut total = 0.0;
    let mut cnt = 0usize;
    for (idx, sv) in avg_range.iter().enumerate() {
        let ok = pairs
            .iter()
            .all(|(rng, crit)| rng.get(idx).map(|c| crit.matches(c)).unwrap_or(false));
        if ok {
            if let Value::Number(x) = sv {
                total += x;
                cnt += 1;
            }
        }
    }
    if cnt == 0 {
        Value::Error(CellError::Div0)
    } else {
        Value::Number(total / cnt as f64)
    }
}

// ---------------------------------------------------------------------------
// Count family
// ---------------------------------------------------------------------------

fn count(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let mut cnt = 0u64;
    for arg in args {
        match arg {
            Value::Ref(_) | Value::Array(_) => {
                for v in ctx.flatten(arg) {
                    if matches!(v, Value::Number(_)) {
                        cnt += 1;
                    }
                }
            }
            Value::Number(_) => cnt += 1,
            Value::Bool(_) => {} // direct bool literals not counted by COUNT
            Value::Text(s) => {
                if super::super::coerce::parse_number_text(s).is_some() {
                    cnt += 1;
                }
            }
            Value::Empty => {}
            Value::Error(_) => {}
        }
    }
    Value::Number(cnt as f64)
}

fn counta(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let mut cnt = 0u64;
    for arg in args {
        match arg {
            Value::Ref(_) | Value::Array(_) => {
                for v in ctx.flatten(arg) {
                    if !matches!(v, Value::Empty) {
                        cnt += 1;
                    }
                }
            }
            Value::Empty => {}
            _ => cnt += 1,
        }
    }
    Value::Number(cnt as f64)
}

fn countblank(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let cells = flat(ctx, &args[0]);
    let cnt = cells
        .iter()
        .filter(|v| matches!(v, Value::Empty) || matches!(v, Value::Text(s) if s.is_empty()))
        .count();
    Value::Number(cnt as f64)
}

fn countif(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let range = flat(ctx, &args[0]);
    let crit = Criteria::parse(&single(&args[1]));
    let cnt = range.iter().filter(|v| crit.matches(v)).count();
    Value::Number(cnt as f64)
}

fn countifs(ctx: &mut dyn Context, args: &[Value]) -> Value {
    if args.len() < 2 || args.len() % 2 != 0 {
        return Value::Error(CellError::Value);
    }
    let mut pairs: Vec<(Vec<Value>, Criteria)> = Vec::new();
    let mut i = 0;
    while i + 1 < args.len() {
        let rng = flat(ctx, &args[i]);
        let crit = Criteria::parse(&single(&args[i + 1]));
        pairs.push((rng, crit));
        i += 2;
    }
    let n = pairs.first().map(|(r, _)| r.len()).unwrap_or(0);
    let mut cnt = 0usize;
    for idx in 0..n {
        if pairs
            .iter()
            .all(|(rng, crit)| rng.get(idx).map(|c| crit.matches(c)).unwrap_or(false))
        {
            cnt += 1;
        }
    }
    Value::Number(cnt as f64)
}

// ---------------------------------------------------------------------------
// Min / Max
// ---------------------------------------------------------------------------

fn max(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                Value::Number(0.0)
            } else {
                Value::Number(ns.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn maxa(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_a(ctx, args) {
        Ok(ns) => {
            if ns.is_empty() {
                Value::Number(0.0)
            } else {
                Value::Number(ns.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn min(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                Value::Number(0.0)
            } else {
                Value::Number(ns.iter().cloned().fold(f64::INFINITY, f64::min))
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn mina(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_a(ctx, args) {
        Ok(ns) => {
            if ns.is_empty() {
                Value::Number(0.0)
            } else {
                Value::Number(ns.iter().cloned().fold(f64::INFINITY, f64::min))
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn maxifs(ctx: &mut dyn Context, args: &[Value]) -> Value {
    // args: max_range, (crit_range, crit)+
    if args.len() < 3 || (args.len() - 1) % 2 != 0 {
        return Value::Error(CellError::Value);
    }
    let max_range = flat(ctx, &args[0]);
    let mut pairs: Vec<(Vec<Value>, Criteria)> = Vec::new();
    let mut i = 1;
    while i + 1 < args.len() {
        let rng = flat(ctx, &args[i]);
        let crit = Criteria::parse(&single(&args[i + 1]));
        pairs.push((rng, crit));
        i += 2;
    }
    let mut result = f64::NEG_INFINITY;
    let mut any = false;
    for (idx, sv) in max_range.iter().enumerate() {
        let ok = pairs
            .iter()
            .all(|(rng, crit)| rng.get(idx).map(|c| crit.matches(c)).unwrap_or(false));
        if ok {
            if let Value::Number(x) = sv {
                result = result.max(*x);
                any = true;
            }
        }
    }
    Value::Number(if any { result } else { 0.0 })
}

fn minifs(ctx: &mut dyn Context, args: &[Value]) -> Value {
    // args: min_range, (crit_range, crit)+
    if args.len() < 3 || (args.len() - 1) % 2 != 0 {
        return Value::Error(CellError::Value);
    }
    let min_range = flat(ctx, &args[0]);
    let mut pairs: Vec<(Vec<Value>, Criteria)> = Vec::new();
    let mut i = 1;
    while i + 1 < args.len() {
        let rng = flat(ctx, &args[i]);
        let crit = Criteria::parse(&single(&args[i + 1]));
        pairs.push((rng, crit));
        i += 2;
    }
    let mut result = f64::INFINITY;
    let mut any = false;
    for (idx, sv) in min_range.iter().enumerate() {
        let ok = pairs
            .iter()
            .all(|(rng, crit)| rng.get(idx).map(|c| crit.matches(c)).unwrap_or(false));
        if ok {
            if let Value::Number(x) = sv {
                result = result.min(*x);
                any = true;
            }
        }
    }
    Value::Number(if any { result } else { 0.0 })
}

// ---------------------------------------------------------------------------
// Median / Mode / Large / Small
// ---------------------------------------------------------------------------

fn median(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(mut ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::Num);
            }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let n = ns.len();
            if n % 2 == 1 {
                Value::Number(ns[n / 2])
            } else {
                Value::Number((ns[n / 2 - 1] + ns[n / 2]) / 2.0)
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn mode_sngl(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::NA);
            }
            // Find the value that appears most often (first one in case of tie).
            let mut best_val = ns[0];
            let mut best_cnt = 0usize;
            // Simple O(n^2) — acceptable for worksheet data sizes.
            for &x in &ns {
                let cnt = ns.iter().filter(|&&y| y == x).count();
                if cnt > best_cnt {
                    best_cnt = cnt;
                    best_val = x;
                }
            }
            if best_cnt < 2 {
                Value::Error(CellError::NA)
            } else {
                Value::Number(best_val)
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn large(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let k = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    match collect_numbers(ctx, &args[..1], false) {
        Ok(mut ns) => {
            let k = k.trunc() as usize;
            if k == 0 || k > ns.len() {
                return Value::Error(CellError::Num);
            }
            ns.sort_by(|a, b| b.partial_cmp(a).unwrap()); // descending
            Value::Number(ns[k - 1])
        }
        Err(e) => Value::Error(e),
    }
}

fn small(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let k = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    match collect_numbers(ctx, &args[..1], false) {
        Ok(mut ns) => {
            let k = k.trunc() as usize;
            if k == 0 || k > ns.len() {
                return Value::Error(CellError::Num);
            }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap()); // ascending
            Value::Number(ns[k - 1])
        }
        Err(e) => Value::Error(e),
    }
}

// ---------------------------------------------------------------------------
// Rank
// ---------------------------------------------------------------------------

fn get_rank_order(args: &[Value]) -> bool {
    // order arg: 0 or omitted → descending (largest=1), non-zero → ascending
    if args.len() >= 3 {
        match to_number(&args[2]) {
            Ok(v) => v != 0.0,
            Err(_) => false,
        }
    } else {
        false
    }
}

fn rank_eq(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let ascending = get_rank_order(args);
    match collect_numbers(ctx, &args[1..2], false) {
        Ok(ns) => {
            if !ns.contains(&x) {
                return Value::Error(CellError::NA);
            }
            let rank = if ascending {
                ns.iter().filter(|&&y| y < x).count() + 1
            } else {
                ns.iter().filter(|&&y| y > x).count() + 1
            };
            Value::Number(rank as f64)
        }
        Err(e) => Value::Error(e),
    }
}

fn rank_avg(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let ascending = get_rank_order(args);
    match collect_numbers(ctx, &args[1..2], false) {
        Ok(ns) => {
            if !ns.contains(&x) {
                return Value::Error(CellError::NA);
            }
            let eq_count = ns.iter().filter(|&&y| y == x).count();
            let rank_first = if ascending {
                ns.iter().filter(|&&y| y < x).count() + 1
            } else {
                ns.iter().filter(|&&y| y > x).count() + 1
            };
            let avg_rank = rank_first as f64 + (eq_count - 1) as f64 / 2.0;
            Value::Number(avg_rank)
        }
        Err(e) => Value::Error(e),
    }
}

// ---------------------------------------------------------------------------
// Variance / Standard deviation
// ---------------------------------------------------------------------------

fn var_s(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => match variance(&ns, false) {
            Ok(v) => Value::Number(v),
            Err(e) => Value::Error(e),
        },
        Err(e) => Value::Error(e),
    }
}

fn var_p(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => match variance(&ns, true) {
            Ok(v) => Value::Number(v),
            Err(e) => Value::Error(e),
        },
        Err(e) => Value::Error(e),
    }
}

fn vara(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_a(ctx, args) {
        Ok(ns) => match variance(&ns, false) {
            Ok(v) => Value::Number(v),
            Err(e) => Value::Error(e),
        },
        Err(e) => Value::Error(e),
    }
}

fn varpa(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_a(ctx, args) {
        Ok(ns) => match variance(&ns, true) {
            Ok(v) => Value::Number(v),
            Err(e) => Value::Error(e),
        },
        Err(e) => Value::Error(e),
    }
}

fn stdev_s(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match var_s(ctx, args) {
        Value::Number(v) => Value::Number(v.sqrt()),
        other => other,
    }
}

fn stdev_p(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match var_p(ctx, args) {
        Value::Number(v) => Value::Number(v.sqrt()),
        other => other,
    }
}

fn stdeva(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match vara(ctx, args) {
        Value::Number(v) => Value::Number(v.sqrt()),
        other => other,
    }
}

fn stdevpa(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match varpa(ctx, args) {
        Value::Number(v) => Value::Number(v.sqrt()),
        other => other,
    }
}

// ---------------------------------------------------------------------------
// Percentile / Quartile
// ---------------------------------------------------------------------------

/// PERCENTILE.INC: rank = p*(n-1), linear interpolation.
fn percentile_inc(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let p = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    if !(0.0..=1.0).contains(&p) {
        return Value::Error(CellError::Num);
    }
    match collect_numbers(ctx, &args[..1], false) {
        Ok(mut ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::Num);
            }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let n = ns.len();
            if n == 1 {
                return Value::Number(ns[0]);
            }
            let rank = p * (n - 1) as f64;
            let lo = rank.floor() as usize;
            let hi = rank.ceil() as usize;
            if lo == hi {
                Value::Number(ns[lo])
            } else {
                let frac = rank - lo as f64;
                Value::Number(ns[lo] + frac * (ns[hi] - ns[lo]))
            }
        }
        Err(e) => Value::Error(e),
    }
}

/// PERCENTILE.EXC: rank = p*(n+1)-1, 1/(n+1) < p < n/(n+1).
fn percentile_exc(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let p = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    match collect_numbers(ctx, &args[..1], false) {
        Ok(mut ns) => {
            let n = ns.len();
            if n == 0 {
                return Value::Error(CellError::Num);
            }
            let lo_p = 1.0 / (n + 1) as f64;
            let hi_p = n as f64 / (n + 1) as f64;
            if p <= 0.0 || p >= 1.0 || p < lo_p || p > hi_p {
                return Value::Error(CellError::Num);
            }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let rank = p * (n + 1) as f64 - 1.0;
            let lo = rank.floor() as usize;
            let hi = (lo + 1).min(n - 1);
            let frac = rank - lo as f64;
            Value::Number(ns[lo] + frac * (ns[hi] - ns[lo]))
        }
        Err(e) => Value::Error(e),
    }
}

fn quartile_inc(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let q = match num(args, 1) {
        Ok(v) => v.trunc() as i64,
        Err(e) => return Value::Error(e),
    };
    let p = match q {
        0 => 0.0,
        1 => 0.25,
        2 => 0.5,
        3 => 0.75,
        4 => 1.0,
        _ => return Value::Error(CellError::Num),
    };
    // Reuse percentile_inc
    percentile_inc(ctx, &[args[0].clone(), Value::Number(p)])
}

fn quartile_exc(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let q = match num(args, 1) {
        Ok(v) => v.trunc() as i64,
        Err(e) => return Value::Error(e),
    };
    let p = match q {
        1 => 0.25,
        2 => 0.5,
        3 => 0.75,
        _ => return Value::Error(CellError::Num),
    };
    percentile_exc(ctx, &[args[0].clone(), Value::Number(p)])
}

/// PERCENTRANK.INC: returns the rank of x within array as a fraction [0,1].
fn percentrank_inc(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let significance = if args.len() >= 3 {
        match num(args, 2) {
            Ok(v) => v.trunc() as usize,
            Err(e) => return Value::Error(e),
        }
    } else {
        3
    };
    match collect_numbers(ctx, &args[..1], false) {
        Ok(mut ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::NA);
            }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let n = ns.len();
            if x < ns[0] || x > ns[n - 1] {
                return Value::Error(CellError::NA);
            }
            // linear interpolation
            let lo = ns.iter().filter(|&&y| y <= x).count() - 1;
            let hi = ns.iter().position(|&y| y >= x).unwrap_or(n - 1);
            let rank = if lo == hi {
                lo as f64 / (n - 1) as f64
            } else {
                let frac = (x - ns[lo]) / (ns[hi] - ns[lo]);
                (lo as f64 + frac) / (n - 1) as f64
            };
            let factor = 10f64.powi(significance as i32);
            Value::Number((rank * factor).floor() / factor)
        }
        Err(e) => Value::Error(e),
    }
}

/// PERCENTRANK.EXC: rank is (position+1)/(n+1) style.
fn percentrank_exc(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let significance = if args.len() >= 3 {
        match num(args, 2) {
            Ok(v) => v.trunc() as usize,
            Err(e) => return Value::Error(e),
        }
    } else {
        3
    };
    match collect_numbers(ctx, &args[..1], false) {
        Ok(mut ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::NA);
            }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let n = ns.len();
            if x <= ns[0] || x >= ns[n - 1] {
                return Value::Error(CellError::NA);
            }
            let lo_count = ns.iter().filter(|&&y| y < x).count();
            let ge_count = ns.iter().filter(|&&y| y >= x).count();
            // interpolate between lo and hi positions
            let lo_rank = lo_count as f64 / (n + 1) as f64;
            let hi_rank = (lo_count + 1) as f64 / (n + 1) as f64;
            let rank = if ge_count > 0 && ns[lo_count] != x {
                let frac = (x - ns[lo_count - 1]) / (ns[lo_count] - ns[lo_count - 1]);
                lo_rank + frac * (hi_rank - lo_rank)
            } else {
                lo_rank
            };
            let factor = 10f64.powi(significance as i32);
            Value::Number((rank * factor).floor() / factor)
        }
        Err(e) => Value::Error(e),
    }
}

// ---------------------------------------------------------------------------
// Correlation / Covariance / Regression
// ---------------------------------------------------------------------------

/// Collect two parallel numeric arrays from two range-valued args.
fn two_arrays(ctx: &mut dyn Context, args: &[Value]) -> Result<(Vec<f64>, Vec<f64>), CellError> {
    let xs: Vec<Value> = ctx.flatten(&args[0]);
    let ys: Vec<Value> = ctx.flatten(&args[1]);
    if xs.len() != ys.len() {
        return Err(CellError::NA);
    }
    let mut xv = Vec::new();
    let mut yv = Vec::new();
    for (x, y) in xs.iter().zip(ys.iter()) {
        match (x, y) {
            (Value::Number(a), Value::Number(b)) => {
                xv.push(*a);
                yv.push(*b);
            }
            (Value::Error(e), _) | (_, Value::Error(e)) => return Err(*e),
            _ => {} // skip non-numeric pairs
        }
    }
    if xv.is_empty() {
        return Err(CellError::Div0);
    }
    Ok((xv, yv))
}

fn means(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    (xs.iter().sum::<f64>() / n, ys.iter().sum::<f64>() / n)
}

fn correl(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match two_arrays(ctx, args) {
        Ok((xs, ys)) => {
            let n = xs.len();
            if n < 2 {
                return Value::Error(CellError::Div0);
            }
            let (mx, my) = means(&xs, &ys);
            let cov: f64 = xs
                .iter()
                .zip(ys.iter())
                .map(|(x, y)| (x - mx) * (y - my))
                .sum();
            let sx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum::<f64>().sqrt();
            let sy: f64 = ys.iter().map(|y| (y - my) * (y - my)).sum::<f64>().sqrt();
            if sx == 0.0 || sy == 0.0 {
                Value::Error(CellError::Div0)
            } else {
                Value::Number(cov / (sx * sy))
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn covariance_p(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match two_arrays(ctx, args) {
        Ok((xs, ys)) => {
            let n = xs.len() as f64;
            if n == 0.0 {
                return Value::Error(CellError::Div0);
            }
            let (mx, my) = means(&xs, &ys);
            let cov: f64 = xs
                .iter()
                .zip(ys.iter())
                .map(|(x, y)| (x - mx) * (y - my))
                .sum::<f64>()
                / n;
            Value::Number(cov)
        }
        Err(e) => Value::Error(e),
    }
}

fn covariance_s(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match two_arrays(ctx, args) {
        Ok((xs, ys)) => {
            let n = xs.len();
            if n < 2 {
                return Value::Error(CellError::Div0);
            }
            let (mx, my) = means(&xs, &ys);
            let cov: f64 = xs
                .iter()
                .zip(ys.iter())
                .map(|(x, y)| (x - mx) * (y - my))
                .sum::<f64>()
                / (n - 1) as f64;
            Value::Number(cov)
        }
        Err(e) => Value::Error(e),
    }
}

fn slope(ctx: &mut dyn Context, args: &[Value]) -> Value {
    // SLOPE(known_ys, known_xs)
    match two_arrays(ctx, args) {
        Ok((ys, xs)) => {
            let n = xs.len();
            if n < 2 {
                return Value::Error(CellError::Div0);
            }
            let (mx, my) = means(&xs, &ys);
            let sxx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
            let sxy: f64 = xs
                .iter()
                .zip(ys.iter())
                .map(|(x, y)| (x - mx) * (y - my))
                .sum();
            if sxx == 0.0 {
                Value::Error(CellError::Div0)
            } else {
                Value::Number(sxy / sxx)
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn intercept(ctx: &mut dyn Context, args: &[Value]) -> Value {
    // INTERCEPT(known_ys, known_xs)
    match two_arrays(ctx, args) {
        Ok((ys, xs)) => {
            let (mx, my) = means(&xs, &ys);
            let sxx: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
            let sxy: f64 = xs
                .iter()
                .zip(ys.iter())
                .map(|(x, y)| (x - mx) * (y - my))
                .sum();
            if sxx == 0.0 {
                Value::Error(CellError::Div0)
            } else {
                let b = sxy / sxx;
                Value::Number(my - b * mx)
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn rsq(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match correl(ctx, args) {
        Value::Number(r) => Value::Number(r * r),
        other => other,
    }
}

fn forecast_linear(ctx: &mut dyn Context, args: &[Value]) -> Value {
    // FORECAST.LINEAR(x, known_ys, known_xs)
    let x = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let slope_val = match two_arrays(ctx, &args[1..]) {
        Ok((ys, xs)) => {
            let (mx, my) = means(&xs, &ys);
            let sxx: f64 = xs.iter().map(|xi| (xi - mx) * (xi - mx)).sum();
            let sxy: f64 = xs
                .iter()
                .zip(ys.iter())
                .map(|(xi, y)| (xi - mx) * (y - my))
                .sum();
            if sxx == 0.0 {
                return Value::Error(CellError::Div0);
            }
            let b = sxy / sxx;
            let a = my - b * mx;
            (b, a)
        }
        Err(e) => return Value::Error(e),
    };
    Value::Number(slope_val.0 * x + slope_val.1)
}

// ---------------------------------------------------------------------------
// Descriptive statistics
// ---------------------------------------------------------------------------

fn devsq(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                return Value::Number(0.0);
            }
            let mean = ns.iter().sum::<f64>() / ns.len() as f64;
            let ss: f64 = ns.iter().map(|x| (x - mean) * (x - mean)).sum();
            Value::Number(ss)
        }
        Err(e) => Value::Error(e),
    }
}

fn avedev(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::Div0);
            }
            let mean = ns.iter().sum::<f64>() / ns.len() as f64;
            let ad: f64 = ns.iter().map(|x| (x - mean).abs()).sum::<f64>() / ns.len() as f64;
            Value::Number(ad)
        }
        Err(e) => Value::Error(e),
    }
}

fn geomean(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::Num);
            }
            if ns.iter().any(|&x| x <= 0.0) {
                return Value::Error(CellError::Num);
            }
            let log_sum: f64 = ns.iter().map(|x| x.ln()).sum();
            Value::Number((log_sum / ns.len() as f64).exp())
        }
        Err(e) => Value::Error(e),
    }
}

fn harmean(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::Num);
            }
            if ns.iter().any(|&x| x <= 0.0) {
                return Value::Error(CellError::Num);
            }
            let recip_sum: f64 = ns.iter().map(|x| 1.0 / x).sum();
            Value::Number(ns.len() as f64 / recip_sum)
        }
        Err(e) => Value::Error(e),
    }
}

fn trimmean(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let p = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    if !(0.0..1.0).contains(&p) {
        return Value::Error(CellError::Num);
    }
    match collect_numbers(ctx, &args[..1], false) {
        Ok(mut ns) => {
            if ns.is_empty() {
                return Value::Error(CellError::Div0);
            }
            ns.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let trim = (ns.len() as f64 * p / 2.0).floor() as usize;
            let trimmed = &ns[trim..ns.len() - trim];
            if trimmed.is_empty() {
                return Value::Error(CellError::Div0);
            }
            Value::Number(trimmed.iter().sum::<f64>() / trimmed.len() as f64)
        }
        Err(e) => Value::Error(e),
    }
}

fn skew(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            let n = ns.len();
            if n < 3 {
                return Value::Error(CellError::Div0);
            }
            let mean = ns.iter().sum::<f64>() / n as f64;
            let s = variance(&ns, false).map(|v| v.sqrt()).unwrap_or(0.0);
            if s == 0.0 {
                return Value::Error(CellError::Div0);
            }
            let nf = n as f64;
            let m3: f64 = ns.iter().map(|x| ((x - mean) / s).powi(3)).sum();
            Value::Number(nf / ((nf - 1.0) * (nf - 2.0)) * m3)
        }
        Err(e) => Value::Error(e),
    }
}

fn kurt(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            let n = ns.len();
            if n < 4 {
                return Value::Error(CellError::Div0);
            }
            let mean = ns.iter().sum::<f64>() / n as f64;
            let s = variance(&ns, false).map(|v| v.sqrt()).unwrap_or(0.0);
            if s == 0.0 {
                return Value::Error(CellError::Div0);
            }
            let nf = n as f64;
            let m4: f64 = ns.iter().map(|x| ((x - mean) / s).powi(4)).sum();
            let kurt = (nf * (nf + 1.0)) / ((nf - 1.0) * (nf - 2.0) * (nf - 3.0)) * m4
                - 3.0 * (nf - 1.0).powi(2) / ((nf - 2.0) * (nf - 3.0));
            Value::Number(kurt)
        }
        Err(e) => Value::Error(e),
    }
}

fn standardize(_: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let mean = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let std = match num(args, 2) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    if std <= 0.0 {
        return Value::Error(CellError::Num);
    }
    Value::Number((x - mean) / std)
}

fn fisher(_: &mut dyn Context, args: &[Value]) -> Value {
    match num(args, 0) {
        Ok(x) => {
            if x <= -1.0 || x >= 1.0 {
                Value::Error(CellError::Num)
            } else {
                Value::Number(0.5 * ((1.0 + x) / (1.0 - x)).ln())
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn fisherinv(_: &mut dyn Context, args: &[Value]) -> Value {
    match num(args, 0) {
        Ok(y) => {
            let e2y = (2.0 * y).exp();
            Value::Number((e2y - 1.0) / (e2y + 1.0))
        }
        Err(e) => Value::Error(e),
    }
}

// ---------------------------------------------------------------------------
// Statistical distributions
// ---------------------------------------------------------------------------

/// Standard normal PDF.
fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

/// Standard normal CDF using Horner's method approximation.
fn norm_cdf(x: f64) -> f64 {
    // Abramowitz & Stegun 26.2.17 approximation (max error ~7.5e-8)
    if x < 0.0 {
        return 1.0 - norm_cdf(-x);
    }
    let t = 1.0 / (1.0 + 0.2316419 * x);
    let poly = t
        * (0.319_381_530
            + t * (-0.356_563_782
                + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    1.0 - norm_pdf(x) * poly
}

/// Inverse normal CDF (rational approximation, Beasley & Springer 1977).
fn norm_inv_cdf(p: f64) -> f64 {
    if p <= 0.0 || p >= 1.0 {
        return f64::NAN;
    }
    // Rational approximation for central region; reflect for upper half.
    const A: [f64; 4] = [2.515_517, 0.802_853, 0.010_328, 0.0];
    const B: [f64; 3] = [1.432_788, 0.189_269, 0.001_308];
    fn rational(t: f64) -> f64 {
        let num = A[0] + t * (A[1] + t * (A[2] + t * A[3]));
        let den = 1.0 + t * (B[0] + t * (B[1] + t * B[2]));
        t - num / den
    }
    if p < 0.5 {
        let t = (-2.0 * p.ln()).sqrt();
        -rational(t)
    } else {
        let t = (-2.0 * (1.0 - p).ln()).sqrt();
        rational(t)
    }
}

fn norm_dist(_: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let mean = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let std = match num(args, 2) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let cumulative = match num(args, 3) {
        Ok(v) => v != 0.0,
        Err(e) => return Value::Error(e),
    };
    if std <= 0.0 {
        return Value::Error(CellError::Num);
    }
    let z = (x - mean) / std;
    if cumulative {
        Value::Number(norm_cdf(z))
    } else {
        Value::Number(norm_pdf(z) / std)
    }
}

fn norm_s_dist(_: &mut dyn Context, args: &[Value]) -> Value {
    let z = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let cumulative = match num(args, 1) {
        Ok(v) => v != 0.0,
        Err(e) => return Value::Error(e),
    };
    if cumulative {
        Value::Number(norm_cdf(z))
    } else {
        Value::Number(norm_pdf(z))
    }
}

fn norm_inv(_: &mut dyn Context, args: &[Value]) -> Value {
    let p = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let mean = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let std = match num(args, 2) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    if std <= 0.0 || p <= 0.0 || p >= 1.0 {
        return Value::Error(CellError::Num);
    }
    let z = norm_inv_cdf(p);
    if z.is_nan() {
        Value::Error(CellError::Num)
    } else {
        Value::Number(mean + z * std)
    }
}

fn norm_s_inv(_: &mut dyn Context, args: &[Value]) -> Value {
    let p = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    if p <= 0.0 || p >= 1.0 {
        return Value::Error(CellError::Num);
    }
    let z = norm_inv_cdf(p);
    if z.is_nan() {
        Value::Error(CellError::Num)
    } else {
        Value::Number(z)
    }
}

/// Regularized incomplete beta function used for BINOM.DIST cumulative.
/// Uses continued fraction / series expansion.
fn regularized_incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    // Use series expansion for x < (a+1)/(a+b+2)
    let threshold = (a + 1.0) / (a + b + 2.0);
    if x < threshold {
        beta_cf(x, a, b)
    } else {
        1.0 - beta_cf(1.0 - x, b, a)
    }
}

fn beta_cf(x: f64, a: f64, b: f64) -> f64 {
    // Lentz's continued fraction method
    let lbeta = super::math::ln_gamma(a) + super::math::ln_gamma(b) - super::math::ln_gamma(a + b);
    let front = (a * x.ln() + b * (1.0 - x).ln() - lbeta).exp() / a;
    let mut f = 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - (a + b) * x / (a + 1.0);
    if d.abs() < 1e-30 {
        d = 1e-30;
    }
    d = 1.0 / d;
    f = d;
    for m in 1..=200 {
        let mf = m as f64;
        // even step
        let num_even = mf * (b - mf) * x / ((a + 2.0 * mf - 1.0) * (a + 2.0 * mf));
        d = 1.0 + num_even * d;
        if d.abs() < 1e-30 {
            d = 1e-30;
        }
        c = 1.0 + num_even / c;
        if c.abs() < 1e-30 {
            c = 1e-30;
        }
        d = 1.0 / d;
        f *= c * d;
        // odd step
        let num_odd = -(a + mf) * (a + b + mf) * x / ((a + 2.0 * mf) * (a + 2.0 * mf + 1.0));
        d = 1.0 + num_odd * d;
        if d.abs() < 1e-30 {
            d = 1e-30;
        }
        c = 1.0 + num_odd / c;
        if c.abs() < 1e-30 {
            c = 1e-30;
        }
        d = 1.0 / d;
        let delta = c * d;
        f *= delta;
        if (delta - 1.0).abs() < 1e-12 {
            break;
        }
    }
    front * f
}

fn binom_dist(_: &mut dyn Context, args: &[Value]) -> Value {
    let k = match num(args, 0) {
        Ok(v) => v.trunc() as i64,
        Err(e) => return Value::Error(e),
    };
    let n = match num(args, 1) {
        Ok(v) => v.trunc() as i64,
        Err(e) => return Value::Error(e),
    };
    let p = match num(args, 2) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let cumulative = match num(args, 3) {
        Ok(v) => v != 0.0,
        Err(e) => return Value::Error(e),
    };
    if k < 0 || n < 0 || k > n || !(0.0..=1.0).contains(&p) {
        return Value::Error(CellError::Num);
    }
    if cumulative {
        // P(X <= k) = I_{1-p}(n-k, k+1)
        let result = regularized_incomplete_beta(1.0 - p, (n - k) as f64, (k + 1) as f64);
        Value::Number(result)
    } else {
        // PMF: C(n,k) * p^k * (1-p)^(n-k)
        let log_pmf = super::math::ln_gamma((n + 1) as f64)
            - super::math::ln_gamma((k + 1) as f64)
            - super::math::ln_gamma((n - k + 1) as f64)
            + k as f64 * p.ln()
            + (n - k) as f64 * (1.0 - p).ln();
        Value::Number(log_pmf.exp())
    }
}

fn poisson_dist(_: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 0) {
        Ok(v) => v.trunc() as i64,
        Err(e) => return Value::Error(e),
    };
    let lambda = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let cumulative = match num(args, 2) {
        Ok(v) => v != 0.0,
        Err(e) => return Value::Error(e),
    };
    if x < 0 || lambda < 0.0 {
        return Value::Error(CellError::Num);
    }
    if cumulative {
        // P(X <= x) = sum_{k=0}^{x} e^{-lambda} * lambda^k / k!
        let mut sum = 0.0;
        let mut term = (-lambda).exp();
        for k in 0..=x {
            sum += term;
            term *= lambda / (k + 1) as f64;
        }
        Value::Number(sum.min(1.0))
    } else {
        let log_pmf = x as f64 * lambda.ln() - lambda - super::math::ln_gamma((x + 1) as f64);
        Value::Number(log_pmf.exp())
    }
}

fn expon_dist(_: &mut dyn Context, args: &[Value]) -> Value {
    let x = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let lambda = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let cumulative = match num(args, 2) {
        Ok(v) => v != 0.0,
        Err(e) => return Value::Error(e),
    };
    if x < 0.0 || lambda <= 0.0 {
        return Value::Error(CellError::Num);
    }
    if cumulative {
        Value::Number(1.0 - (-lambda * x).exp())
    } else {
        Value::Number(lambda * (-lambda * x).exp())
    }
}

fn confidence_norm(_: &mut dyn Context, args: &[Value]) -> Value {
    let alpha = match num(args, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let std = match num(args, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let n = match num(args, 2) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    if alpha <= 0.0 || alpha >= 1.0 || std <= 0.0 || n < 1.0 {
        return Value::Error(CellError::Num);
    }
    let z = norm_inv_cdf(1.0 - alpha / 2.0);
    Value::Number(z * std / n.sqrt())
}

fn gauss(_: &mut dyn Context, args: &[Value]) -> Value {
    match num(args, 0) {
        Ok(z) => Value::Number(norm_cdf(z) - 0.5),
        Err(e) => Value::Error(e),
    }
}

fn phi(_: &mut dyn Context, args: &[Value]) -> Value {
    match num(args, 0) {
        Ok(x) => Value::Number(norm_pdf(x)),
        Err(e) => Value::Error(e),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::formula::functions::testutil::{TestCtx, rng};

    fn ctx() -> TestCtx {
        TestCtx::new()
    }

    // ---- AVERAGE -----------------------------------------------------------

    #[test]
    fn average_basic() {
        let mut c = ctx();
        assert_eq!(
            average(
                &mut c,
                &[Value::Number(1.0), Value::Number(2.0), Value::Number(3.0)]
            ),
            Value::Number(2.0)
        );
    }

    #[test]
    fn average_empty_range() {
        let mut c = ctx();
        assert_eq!(
            average(&mut c, &[Value::Empty]),
            Value::Error(CellError::Div0)
        );
    }

    #[test]
    fn average_skips_text_in_range() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(10.0)),
            (1, 0, Value::Text("hello".into())),
            (2, 0, Value::Number(20.0)),
        ]);
        assert_eq!(average(&mut c, &[rng(0, 0, 2, 0)]), Value::Number(15.0));
    }

    // ---- AVERAGEA ----------------------------------------------------------

    #[test]
    fn averagea_counts_text_as_zero() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(10.0)),
            (1, 0, Value::Text("hello".into())),
            (2, 0, Value::Number(20.0)),
        ]);
        // 10 + 0 + 20 = 30, count = 3 → 10
        assert_eq!(averagea(&mut c, &[rng(0, 0, 2, 0)]), Value::Number(10.0));
    }

    // ---- AVERAGEIF ---------------------------------------------------------

    #[test]
    fn averageif_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(5.0)),
            (2, 0, Value::Number(10.0)),
        ]);
        let r = averageif(&mut c, &[rng(0, 0, 2, 0), Value::Text(">3".into())]);
        assert_eq!(r, Value::Number(7.5));
    }

    #[test]
    fn averageif_no_match() {
        let mut c = TestCtx::with_cells(&[(0, 0, Value::Number(1.0))]);
        let r = averageif(&mut c, &[rng(0, 0, 0, 0), Value::Text(">100".into())]);
        assert_eq!(r, Value::Error(CellError::Div0));
    }

    // ---- COUNT / COUNTA ----------------------------------------------------

    #[test]
    fn count_only_numbers() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Text("x".into())),
            (2, 0, Value::Bool(true)),
            (3, 0, Value::Empty),
        ]);
        assert_eq!(count(&mut c, &[rng(0, 0, 3, 0)]), Value::Number(1.0));
    }

    #[test]
    fn counta_non_empty() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Text("x".into())),
            (2, 0, Value::Bool(true)),
            (3, 0, Value::Empty),
        ]);
        assert_eq!(counta(&mut c, &[rng(0, 0, 3, 0)]), Value::Number(3.0));
    }

    #[test]
    fn countblank_fn() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Empty),
            (2, 0, Value::Text("".into())),
        ]);
        assert_eq!(countblank(&mut c, &[rng(0, 0, 2, 0)]), Value::Number(2.0));
    }

    // ---- COUNTIF / COUNTIFS ------------------------------------------------

    #[test]
    fn countif_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(5.0)),
            (2, 0, Value::Number(10.0)),
        ]);
        assert_eq!(
            countif(&mut c, &[rng(0, 0, 2, 0), Value::Text(">3".into())]),
            Value::Number(2.0)
        );
    }

    #[test]
    fn countifs_two_criteria() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(5.0)),
            (1, 0, Value::Number(10.0)),
            (2, 0, Value::Number(15.0)),
        ]);
        let r = countifs(
            &mut c,
            &[
                rng(0, 0, 2, 0),
                Value::Text(">=5".into()),
                rng(0, 0, 2, 0),
                Value::Text("<=10".into()),
            ],
        );
        assert_eq!(r, Value::Number(2.0));
    }

    // ---- MAX / MIN ---------------------------------------------------------

    #[test]
    fn max_basic() {
        let mut c = ctx();
        assert_eq!(
            max(
                &mut c,
                &[Value::Number(3.0), Value::Number(1.0), Value::Number(2.0)]
            ),
            Value::Number(3.0)
        );
    }

    #[test]
    fn min_basic() {
        let mut c = ctx();
        assert_eq!(
            min(
                &mut c,
                &[Value::Number(3.0), Value::Number(1.0), Value::Number(2.0)]
            ),
            Value::Number(1.0)
        );
    }

    #[test]
    fn max_empty_returns_zero() {
        let mut c = ctx();
        assert_eq!(max(&mut c, &[Value::Empty]), Value::Number(0.0));
    }

    // ---- MEDIAN ------------------------------------------------------------

    #[test]
    fn median_odd() {
        let mut c = ctx();
        assert_eq!(
            median(
                &mut c,
                &[Value::Number(1.0), Value::Number(2.0), Value::Number(3.0)]
            ),
            Value::Number(2.0)
        );
    }

    #[test]
    fn median_even() {
        let mut c = ctx();
        // Excel: MEDIAN(1,2,3,4) = 2.5
        assert_eq!(
            median(
                &mut c,
                &[
                    Value::Number(1.0),
                    Value::Number(2.0),
                    Value::Number(3.0),
                    Value::Number(4.0)
                ]
            ),
            Value::Number(2.5)
        );
    }

    #[test]
    fn median_empty_error() {
        let mut c = ctx();
        assert_eq!(
            median(&mut c, &[Value::Empty]),
            Value::Error(CellError::Num)
        );
    }

    // ---- MODE.SNGL ---------------------------------------------------------

    #[test]
    fn mode_basic() {
        let mut c = ctx();
        assert_eq!(
            mode_sngl(
                &mut c,
                &[
                    Value::Number(1.0),
                    Value::Number(2.0),
                    Value::Number(2.0),
                    Value::Number(3.0)
                ]
            ),
            Value::Number(2.0)
        );
    }

    #[test]
    fn mode_no_repeat() {
        let mut c = ctx();
        assert_eq!(
            mode_sngl(
                &mut c,
                &[Value::Number(1.0), Value::Number(2.0), Value::Number(3.0)]
            ),
            Value::Error(CellError::NA)
        );
    }

    // ---- LARGE / SMALL -----------------------------------------------------

    #[test]
    fn large_small() {
        let mut c = ctx();
        let data = vec![
            Value::Number(3.0),
            Value::Number(1.0),
            Value::Number(4.0),
            Value::Number(2.0),
        ];
        assert_eq!(
            large(&mut c, &[data[0].clone(), Value::Number(1.0)]),
            Value::Number(3.0)
        );
        // Use range for multi-value
        let mut c2 = TestCtx::with_cells(&[
            (0, 0, Value::Number(3.0)),
            (1, 0, Value::Number(1.0)),
            (2, 0, Value::Number(4.0)),
            (3, 0, Value::Number(2.0)),
        ]);
        assert_eq!(
            large(&mut c2, &[rng(0, 0, 3, 0), Value::Number(2.0)]),
            Value::Number(3.0)
        );
        assert_eq!(
            small(&mut c2, &[rng(0, 0, 3, 0), Value::Number(2.0)]),
            Value::Number(2.0)
        );
    }

    #[test]
    fn large_out_of_range() {
        let mut c = TestCtx::with_cells(&[(0, 0, Value::Number(1.0))]);
        assert_eq!(
            large(&mut c, &[rng(0, 0, 0, 0), Value::Number(5.0)]),
            Value::Error(CellError::Num)
        );
    }

    // ---- RANK.EQ / RANK.AVG ------------------------------------------------

    #[test]
    fn rank_eq_desc() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(7.0)),
            (1, 0, Value::Number(3.0)),
            (2, 0, Value::Number(5.0)),
        ]);
        // 7 is rank 1 in descending
        assert_eq!(
            rank_eq(&mut c, &[Value::Number(7.0), rng(0, 0, 2, 0)]),
            Value::Number(1.0)
        );
    }

    #[test]
    fn rank_eq_asc() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(7.0)),
            (1, 0, Value::Number(3.0)),
            (2, 0, Value::Number(5.0)),
        ]);
        // 3 is rank 1 ascending
        assert_eq!(
            rank_eq(
                &mut c,
                &[Value::Number(3.0), rng(0, 0, 2, 0), Value::Number(1.0)]
            ),
            Value::Number(1.0)
        );
    }

    #[test]
    fn rank_avg_ties() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(5.0)),
            (1, 0, Value::Number(5.0)),
            (2, 0, Value::Number(3.0)),
        ]);
        // Both 5s tie for rank 1 and 2, avg = 1.5
        assert_eq!(
            rank_avg(&mut c, &[Value::Number(5.0), rng(0, 0, 2, 0)]),
            Value::Number(1.5)
        );
    }

    // ---- STDEV / VAR -------------------------------------------------------

    #[test]
    fn stdev_s_excel_example() {
        // Excel: STDEV.S(2,4,4,4,5,5,7,9) ≈ 2.138...
        let mut c = ctx();
        let data = vec![
            Value::Number(2.0),
            Value::Number(4.0),
            Value::Number(4.0),
            Value::Number(4.0),
            Value::Number(5.0),
            Value::Number(5.0),
            Value::Number(7.0),
            Value::Number(9.0),
        ];
        if let Value::Number(v) = stdev_s(&mut c, &data) {
            let diff = (v - 2.138_089_935_325_936).abs();
            assert!(diff < 1e-6, "stdev_s got {v}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn stdev_p_basic() {
        let mut c = ctx();
        // Population std of [2,4] = 1.0
        assert_eq!(
            stdev_p(&mut c, &[Value::Number(2.0), Value::Number(4.0)]),
            Value::Number(1.0)
        );
    }

    #[test]
    fn var_s_single_error() {
        let mut c = ctx();
        assert_eq!(
            var_s(&mut c, &[Value::Number(5.0)]),
            Value::Error(CellError::Div0)
        );
    }

    // ---- PERCENTILE.INC ----------------------------------------------------

    #[test]
    fn percentile_inc_excel() {
        // Excel: PERCENTILE.INC({1,2,3,4}, 0.25) = 1.75
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(2.0)),
            (2, 0, Value::Number(3.0)),
            (3, 0, Value::Number(4.0)),
        ]);
        assert_eq!(
            percentile_inc(&mut c, &[rng(0, 0, 3, 0), Value::Number(0.25)]),
            Value::Number(1.75)
        );
    }

    #[test]
    fn percentile_inc_edges() {
        let mut c = TestCtx::with_cells(&[(0, 0, Value::Number(1.0)), (1, 0, Value::Number(2.0))]);
        assert_eq!(
            percentile_inc(&mut c, &[rng(0, 0, 1, 0), Value::Number(0.0)]),
            Value::Number(1.0)
        );
        let mut c2 = TestCtx::with_cells(&[(0, 0, Value::Number(1.0)), (1, 0, Value::Number(2.0))]);
        assert_eq!(
            percentile_inc(&mut c2, &[rng(0, 0, 1, 0), Value::Number(1.0)]),
            Value::Number(2.0)
        );
    }

    #[test]
    fn percentile_inc_invalid_p() {
        let mut c = TestCtx::with_cells(&[(0, 0, Value::Number(1.0))]);
        assert_eq!(
            percentile_inc(&mut c, &[rng(0, 0, 0, 0), Value::Number(1.5)]),
            Value::Error(CellError::Num)
        );
    }

    // ---- QUARTILE.INC ------------------------------------------------------

    #[test]
    fn quartile_inc_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(2.0)),
            (2, 0, Value::Number(3.0)),
            (3, 0, Value::Number(4.0)),
        ]);
        // Q2 = median = 2.5
        assert_eq!(
            quartile_inc(&mut c, &[rng(0, 0, 3, 0), Value::Number(2.0)]),
            Value::Number(2.5)
        );
    }

    // ---- CORREL / COVARIANCE -----------------------------------------------

    #[test]
    fn correl_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(2.0)),
            (2, 0, Value::Number(3.0)),
            (0, 1, Value::Number(1.0)),
            (1, 1, Value::Number(2.0)),
            (2, 1, Value::Number(3.0)),
        ]);
        // Perfect positive correlation (allow floating-point near-1)
        if let Value::Number(v) = correl(&mut c, &[rng(0, 0, 2, 0), rng(0, 1, 2, 1)]) {
            assert!((v - 1.0).abs() < 1e-10, "correl={v}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn covariance_p_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(2.0)),
            (0, 1, Value::Number(3.0)),
            (1, 1, Value::Number(4.0)),
        ]);
        // COV_P([1,2],[3,4]) = 0.25
        assert_eq!(
            covariance_p(&mut c, &[rng(0, 0, 1, 0), rng(0, 1, 1, 1)]),
            Value::Number(0.25)
        );
    }

    // ---- SLOPE / INTERCEPT / RSQ -------------------------------------------

    #[test]
    fn slope_intercept() {
        // y = 2x + 1: slope=2, intercept=1
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(3.0)),
            (1, 0, Value::Number(5.0)),
            (2, 0, Value::Number(7.0)),
            (0, 1, Value::Number(1.0)),
            (1, 1, Value::Number(2.0)),
            (2, 1, Value::Number(3.0)),
        ]);
        if let Value::Number(s) = slope(&mut c, &[rng(0, 0, 2, 0), rng(0, 1, 2, 1)]) {
            assert!((s - 2.0).abs() < 1e-10, "slope={s}");
        } else {
            panic!("expected number");
        }
        let mut c2 = TestCtx::with_cells(&[
            (0, 0, Value::Number(3.0)),
            (1, 0, Value::Number(5.0)),
            (2, 0, Value::Number(7.0)),
            (0, 1, Value::Number(1.0)),
            (1, 1, Value::Number(2.0)),
            (2, 1, Value::Number(3.0)),
        ]);
        if let Value::Number(ic) = intercept(&mut c2, &[rng(0, 0, 2, 0), rng(0, 1, 2, 1)]) {
            assert!((ic - 1.0).abs() < 1e-10, "intercept={ic}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn rsq_perfect() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(2.0)),
            (0, 1, Value::Number(1.0)),
            (1, 1, Value::Number(2.0)),
        ]);
        if let Value::Number(v) = rsq(&mut c, &[rng(0, 0, 1, 0), rng(0, 1, 1, 1)]) {
            assert!((v - 1.0).abs() < 1e-10, "rsq={v}");
        } else {
            panic!("expected number");
        }
    }

    // ---- DEVSQ / AVEDEV ----------------------------------------------------

    #[test]
    fn devsq_basic() {
        let mut c = ctx();
        // {1,2,3}: mean=2, SS=(1+0+1)=2
        assert_eq!(
            devsq(
                &mut c,
                &[Value::Number(1.0), Value::Number(2.0), Value::Number(3.0)]
            ),
            Value::Number(2.0)
        );
    }

    #[test]
    fn avedev_basic() {
        let mut c = ctx();
        // {2,4}: mean=3, avg |deviation| = 1
        assert_eq!(
            avedev(&mut c, &[Value::Number(2.0), Value::Number(4.0)]),
            Value::Number(1.0)
        );
    }

    // ---- GEOMEAN / HARMEAN -------------------------------------------------

    #[test]
    fn geomean_basic() {
        let mut c = ctx();
        // GEOMEAN(4,9) = 6.0
        if let Value::Number(v) = geomean(&mut c, &[Value::Number(4.0), Value::Number(9.0)]) {
            assert!((v - 6.0).abs() < 1e-10);
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn geomean_negative_error() {
        let mut c = ctx();
        assert_eq!(
            geomean(&mut c, &[Value::Number(-1.0)]),
            Value::Error(CellError::Num)
        );
    }

    #[test]
    fn harmean_basic() {
        let mut c = ctx();
        // HARMEAN(1,2,4) = 3/(1+0.5+0.25) = 1.714...
        if let Value::Number(v) = harmean(
            &mut c,
            &[Value::Number(1.0), Value::Number(2.0), Value::Number(4.0)],
        ) {
            assert!((v - 12.0 / 7.0).abs() < 1e-10, "harmean={v}");
        } else {
            panic!("expected number");
        }
    }

    // ---- TRIMMEAN ----------------------------------------------------------

    #[test]
    fn trimmean_basic() {
        let mut c = ctx();
        // TRIMMEAN({1,2,3,4,5,6,7,8,9,10}, 0.2) trims 1 from each end → mean(2..9)=5.5
        let data: Vec<Value> = (1..=10).map(|i| Value::Number(i as f64)).collect();
        if let Value::Number(v) = trimmean(
            &mut c,
            &[
                // Use all as direct scalar args for simplicity
                Value::Number(1.0),
                Value::Number(0.2),
            ],
        ) {
            // Single element after trim p/2=0.1 → trim 0 elements → mean(1)=1
            let _ = v;
        }
        // More meaningful: use range
        let mut c2 = TestCtx::with_cells(
            &(1..=10u32)
                .map(|i| (i - 1, 0, Value::Number(i as f64)))
                .collect::<Vec<_>>(),
        );
        if let Value::Number(v) = trimmean(&mut c2, &[rng(0, 0, 9, 0), Value::Number(0.2)]) {
            assert!((v - 5.5).abs() < 1e-10, "trimmean={v}");
        } else {
            panic!("expected number");
        }
    }

    // ---- SKEW / KURT -------------------------------------------------------

    #[test]
    fn skew_symmetric() {
        let mut c = ctx();
        // Symmetric distribution: skew should be 0
        let data = vec![
            Value::Number(1.0),
            Value::Number(2.0),
            Value::Number(3.0),
            Value::Number(4.0),
            Value::Number(5.0),
        ];
        if let Value::Number(v) = skew(&mut c, &data) {
            assert!(v.abs() < 1e-10, "skew={v}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn skew_too_few() {
        let mut c = ctx();
        assert_eq!(
            skew(&mut c, &[Value::Number(1.0), Value::Number(2.0)]),
            Value::Error(CellError::Div0)
        );
    }

    // ---- STANDARDIZE -------------------------------------------------------

    #[test]
    fn standardize_basic() {
        let mut c = ctx();
        assert_eq!(
            standardize(
                &mut c,
                &[Value::Number(5.0), Value::Number(3.0), Value::Number(2.0)]
            ),
            Value::Number(1.0)
        );
    }

    #[test]
    fn standardize_invalid_std() {
        let mut c = ctx();
        assert_eq!(
            standardize(
                &mut c,
                &[Value::Number(5.0), Value::Number(3.0), Value::Number(0.0)]
            ),
            Value::Error(CellError::Num)
        );
    }

    // ---- FISHER / FISHERINV ------------------------------------------------

    #[test]
    fn fisher_fisherinv() {
        let mut c = ctx();
        let x = 0.5;
        if let Value::Number(f) = fisher(&mut c, &[Value::Number(x)]) {
            if let Value::Number(inv) = fisherinv(&mut c, &[Value::Number(f)]) {
                assert!((inv - x).abs() < 1e-10, "round-trip failed: {inv}");
            } else {
                panic!("fisherinv failed");
            }
        } else {
            panic!("fisher failed");
        }
    }

    #[test]
    fn fisher_out_of_range() {
        let mut c = ctx();
        assert_eq!(
            fisher(&mut c, &[Value::Number(1.0)]),
            Value::Error(CellError::Num)
        );
        assert_eq!(
            fisher(&mut c, &[Value::Number(-1.0)]),
            Value::Error(CellError::Num)
        );
    }

    // ---- NORM.DIST ---------------------------------------------------------

    #[test]
    fn norm_dist_cumulative() {
        let mut c = ctx();
        // NORM.DIST(0, 0, 1, TRUE) = 0.5
        if let Value::Number(v) = norm_dist(
            &mut c,
            &[
                Value::Number(0.0),
                Value::Number(0.0),
                Value::Number(1.0),
                Value::Number(1.0),
            ],
        ) {
            assert!((v - 0.5).abs() < 1e-6, "norm_dist={v}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn norm_dist_pdf() {
        let mut c = ctx();
        // NORM.DIST(0, 0, 1, FALSE) = 1/sqrt(2π) ≈ 0.3989...
        if let Value::Number(v) = norm_dist(
            &mut c,
            &[
                Value::Number(0.0),
                Value::Number(0.0),
                Value::Number(1.0),
                Value::Number(0.0),
            ],
        ) {
            let expected = 1.0 / (2.0 * std::f64::consts::PI).sqrt();
            assert!((v - expected).abs() < 1e-6, "norm_pdf={v}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn norm_dist_invalid_std() {
        let mut c = ctx();
        assert_eq!(
            norm_dist(
                &mut c,
                &[
                    Value::Number(0.0),
                    Value::Number(0.0),
                    Value::Number(-1.0),
                    Value::Number(1.0),
                ]
            ),
            Value::Error(CellError::Num)
        );
    }

    // ---- NORM.S.INV / NORM.INV ---------------------------------------------

    #[test]
    fn norm_s_inv_roundtrip() {
        let mut c = ctx();
        // norm_s_dist(norm_s_inv(0.75), cumulative) ≈ 0.75
        if let Value::Number(z) = norm_s_inv(&mut c, &[Value::Number(0.75)]) {
            let cdf = norm_cdf(z);
            assert!((cdf - 0.75).abs() < 1e-4, "roundtrip {cdf}");
        } else {
            panic!("expected number");
        }
    }

    // ---- BINOM.DIST --------------------------------------------------------

    #[test]
    fn binom_dist_pmf() {
        let mut c = ctx();
        // P(X=2 | n=5, p=0.5) = C(5,2)*0.5^5 = 10/32 = 0.3125
        if let Value::Number(v) = binom_dist(
            &mut c,
            &[
                Value::Number(2.0),
                Value::Number(5.0),
                Value::Number(0.5),
                Value::Number(0.0),
            ],
        ) {
            assert!((v - 0.3125).abs() < 1e-6, "binom_pmf={v}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn binom_dist_cdf() {
        let mut c = ctx();
        // P(X<=2 | n=5, p=0.5) = 0.5
        if let Value::Number(v) = binom_dist(
            &mut c,
            &[
                Value::Number(2.0),
                Value::Number(5.0),
                Value::Number(0.5),
                Value::Number(1.0),
            ],
        ) {
            assert!((v - 0.5).abs() < 1e-4, "binom_cdf={v}");
        } else {
            panic!("expected number");
        }
    }

    // ---- POISSON.DIST ------------------------------------------------------

    #[test]
    fn poisson_dist_pmf() {
        let mut c = ctx();
        // P(X=2 | lambda=3) = e^{-3} * 9/2 ≈ 0.2240...
        if let Value::Number(v) = poisson_dist(
            &mut c,
            &[Value::Number(2.0), Value::Number(3.0), Value::Number(0.0)],
        ) {
            let expected = (-3.0_f64).exp() * 9.0 / 2.0;
            assert!(
                (v - expected).abs() < 1e-8,
                "poisson_pmf={v} expected={expected}"
            );
        } else {
            panic!("expected number");
        }
    }

    // ---- EXPON.DIST --------------------------------------------------------

    #[test]
    fn expon_dist_cdf() {
        let mut c = ctx();
        // P(X<=1 | lambda=1) = 1 - e^{-1}
        if let Value::Number(v) = expon_dist(
            &mut c,
            &[Value::Number(1.0), Value::Number(1.0), Value::Number(1.0)],
        ) {
            let expected = 1.0 - (-1.0_f64).exp();
            assert!((v - expected).abs() < 1e-10, "expon_cdf={v}");
        } else {
            panic!("expected number");
        }
    }

    // ---- GAUSS / PHI -------------------------------------------------------

    #[test]
    fn gauss_zero() {
        let mut c = ctx();
        // GAUSS(0) = Phi(0) - 0.5 = 0
        if let Value::Number(v) = gauss(&mut c, &[Value::Number(0.0)]) {
            assert!(v.abs() < 1e-6, "gauss(0)={v}");
        } else {
            panic!("expected number");
        }
    }

    #[test]
    fn phi_zero() {
        let mut c = ctx();
        // PHI(0) = 1/sqrt(2π)
        if let Value::Number(v) = phi(&mut c, &[Value::Number(0.0)]) {
            let expected = 1.0 / (2.0 * std::f64::consts::PI).sqrt();
            assert!((v - expected).abs() < 1e-10);
        } else {
            panic!("expected number");
        }
    }

    // ---- MAXIFS / MINIFS ---------------------------------------------------

    #[test]
    fn maxifs_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(10.0)),
            (1, 0, Value::Number(20.0)),
            (2, 0, Value::Number(30.0)),
            (0, 1, Value::Text("a".into())),
            (1, 1, Value::Text("b".into())),
            (2, 1, Value::Text("a".into())),
        ]);
        let r = maxifs(
            &mut c,
            &[rng(0, 0, 2, 0), rng(0, 1, 2, 1), Value::Text("a".into())],
        );
        assert_eq!(r, Value::Number(30.0));
    }

    #[test]
    fn minifs_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(10.0)),
            (1, 0, Value::Number(20.0)),
            (2, 0, Value::Number(30.0)),
            (0, 1, Value::Text("a".into())),
            (1, 1, Value::Text("b".into())),
            (2, 1, Value::Text("a".into())),
        ]);
        let r = minifs(
            &mut c,
            &[rng(0, 0, 2, 0), rng(0, 1, 2, 1), Value::Text("a".into())],
        );
        assert_eq!(r, Value::Number(10.0));
    }

    // ---- FORECAST.LINEAR ---------------------------------------------------

    #[test]
    fn forecast_linear_basic() {
        // y = 2x+1: forecast at x=4 → 9
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(3.0)),
            (1, 0, Value::Number(5.0)),
            (2, 0, Value::Number(7.0)),
            (0, 1, Value::Number(1.0)),
            (1, 1, Value::Number(2.0)),
            (2, 1, Value::Number(3.0)),
        ]);
        if let Value::Number(v) = forecast_linear(
            &mut c,
            &[Value::Number(4.0), rng(0, 0, 2, 0), rng(0, 1, 2, 1)],
        ) {
            assert!((v - 9.0).abs() < 1e-10, "forecast={v}");
        } else {
            panic!("expected number");
        }
    }

    // ---- CONFIDENCE.NORM ---------------------------------------------------

    #[test]
    fn confidence_norm_basic() {
        let mut c = ctx();
        // For alpha=0.05, std=1, n=100: z≈1.96, result≈0.196
        if let Value::Number(v) = confidence_norm(
            &mut c,
            &[
                Value::Number(0.05),
                Value::Number(1.0),
                Value::Number(100.0),
            ],
        ) {
            assert!(v > 0.18 && v < 0.21, "confidence={v}");
        } else {
            panic!("expected number");
        }
    }

    // ---- PERCENTRANK.INC ---------------------------------------------------

    #[test]
    fn percentrank_inc_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(2.0)),
            (2, 0, Value::Number(3.0)),
            (3, 0, Value::Number(4.0)),
        ]);
        // rank of 2 in [1,2,3,4] with INC = 1/(4-1) = 0.333
        if let Value::Number(v) = percentrank_inc(&mut c, &[rng(0, 0, 3, 0), Value::Number(2.0)]) {
            assert!((v - 0.333).abs() < 0.001, "percentrank={v}");
        } else {
            panic!("expected number");
        }
    }
}
