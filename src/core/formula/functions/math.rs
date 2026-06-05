//! Math & trigonometry functions.

use std::cell::Cell as StdCell;

use super::{Criteria, Registry, VARIADIC, collect_numbers};
use crate::core::error::CellError;
use crate::core::formula::coerce::to_number;
use crate::core::formula::context::Context;
use crate::core::formula::value::Value;

pub fn register(r: &mut Registry) {
    // aggregation
    r.add("SUM", 1, VARIADIC, false, sum);
    r.add("PRODUCT", 1, VARIADIC, false, product);
    r.add("SUMSQ", 1, VARIADIC, false, sumsq);
    r.add("SUMIF", 2, 3, false, sumif);
    r.add("SUMIFS", 3, VARIADIC, false, sumifs);
    r.add("SUMPRODUCT", 1, VARIADIC, false, sumproduct);

    // rounding
    r.add("ROUND", 2, 2, false, round);
    r.add("ROUNDUP", 2, 2, false, roundup);
    r.add("ROUNDDOWN", 2, 2, false, rounddown);
    r.add("MROUND", 2, 2, false, mround);
    r.add("TRUNC", 1, 2, false, trunc);
    r.add("INT", 1, 1, false, int_fn);
    r.add("CEILING.MATH", 1, 3, false, ceiling_math);
    r.add("FLOOR.MATH", 1, 3, false, floor_math);
    r.add("CEILING", 2, 2, false, ceiling);
    r.add("FLOOR", 2, 2, false, floor);
    r.add("CEILING.PRECISE", 1, 2, false, ceiling_precise);
    r.add("FLOOR.PRECISE", 1, 2, false, floor_precise);
    r.add("ISO.CEILING", 1, 2, false, ceiling_precise);
    r.add("EVEN", 1, 1, false, even);
    r.add("ODD", 1, 1, false, odd);

    // basic
    r.add("ABS", 1, 1, false, |_, a| unary(a, f64::abs));
    r.add("SIGN", 1, 1, false, sign);
    r.add("MOD", 2, 2, false, mod_fn);
    r.add("QUOTIENT", 2, 2, false, quotient);
    r.add("POWER", 2, 2, false, power);
    r.add("SQRT", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x < 0.0 {
                Err(CellError::Num)
            } else {
                Ok(x.sqrt())
            }
        })
    });
    r.add("SQRTPI", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x < 0.0 {
                Err(CellError::Num)
            } else {
                Ok((x * std::f64::consts::PI).sqrt())
            }
        })
    });
    r.add("EXP", 1, 1, false, |_, a| unary(a, f64::exp));
    r.add("LN", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x <= 0.0 {
                Err(CellError::Num)
            } else {
                Ok(x.ln())
            }
        })
    });
    r.add("LOG10", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x <= 0.0 {
                Err(CellError::Num)
            } else {
                Ok(x.log10())
            }
        })
    });
    r.add("LOG", 1, 2, false, log);

    // constants
    r.add("PI", 0, 0, false, |_, _| {
        Value::Number(std::f64::consts::PI)
    });

    // trig
    r.add("SIN", 1, 1, false, |_, a| unary(a, f64::sin));
    r.add("COS", 1, 1, false, |_, a| unary(a, f64::cos));
    r.add("TAN", 1, 1, false, |_, a| unary(a, f64::tan));
    r.add("ASIN", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(CellError::Num)
            } else {
                Ok(x.asin())
            }
        })
    });
    r.add("ACOS", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if !(-1.0..=1.0).contains(&x) {
                Err(CellError::Num)
            } else {
                Ok(x.acos())
            }
        })
    });
    r.add("ATAN", 1, 1, false, |_, a| unary(a, f64::atan));
    r.add("ATAN2", 2, 2, false, atan2);
    r.add("SINH", 1, 1, false, |_, a| unary(a, f64::sinh));
    r.add("COSH", 1, 1, false, |_, a| unary(a, f64::cosh));
    r.add("TANH", 1, 1, false, |_, a| unary(a, f64::tanh));
    r.add("ASINH", 1, 1, false, |_, a| unary(a, f64::asinh));
    r.add("ACOSH", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x < 1.0 {
                Err(CellError::Num)
            } else {
                Ok(x.acosh())
            }
        })
    });
    r.add("ATANH", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x.abs() >= 1.0 {
                Err(CellError::Num)
            } else {
                Ok(x.atanh())
            }
        })
    });
    r.add("SEC", 1, 1, false, |_, a| unary(a, |x| 1.0 / x.cos()));
    r.add("CSC", 1, 1, false, |_, a| unary(a, |x| 1.0 / x.sin()));
    r.add("COT", 1, 1, false, |_, a| unary(a, |x| 1.0 / x.tan()));
    r.add("SECH", 1, 1, false, |_, a| unary(a, |x| 1.0 / x.cosh()));
    r.add("CSCH", 1, 1, false, |_, a| unary(a, |x| 1.0 / x.sinh()));
    r.add("COTH", 1, 1, false, |_, a| unary(a, |x| 1.0 / x.tanh()));
    r.add("ACOT", 1, 1, false, |_, a| {
        unary(a, |x| std::f64::consts::FRAC_PI_2 - x.atan())
    });
    r.add("ACOTH", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x.abs() <= 1.0 {
                Err(CellError::Num)
            } else {
                Ok((1.0 / x).atanh())
            }
        })
    });
    r.add("DEGREES", 1, 1, false, |_, a| unary(a, f64::to_degrees));
    r.add("RADIANS", 1, 1, false, |_, a| unary(a, f64::to_radians));

    // combinatorics
    r.add("FACT", 1, 1, false, fact);
    r.add("FACTDOUBLE", 1, 1, false, factdouble);
    r.add("COMBIN", 2, 2, false, combin);
    r.add("COMBINA", 2, 2, false, combina);
    r.add("PERMUT", 2, 2, false, permut);
    r.add("PERMUTATIONA", 2, 2, false, permutationa);
    r.add("GCD", 1, VARIADIC, false, gcd);
    r.add("LCM", 1, VARIADIC, false, lcm);

    // random (volatile)
    r.add("RAND", 0, 0, true, |_, _| Value::Number(next_rand()));
    r.add("RANDBETWEEN", 2, 2, true, randbetween);

    // misc
    r.add("BASE", 2, 3, false, base);
    r.add("DECIMAL", 2, 2, false, decimal);
    r.add("ARABIC", 1, 1, false, arabic);
    r.add("ROMAN", 1, 2, false, roman);
    r.add("GAMMALN", 1, 1, false, |_, a| {
        guarded(a, |x| {
            if x <= 0.0 {
                Err(CellError::Num)
            } else {
                Ok(ln_gamma(x))
            }
        })
    });
}

// --- helpers ---------------------------------------------------------------

fn n(args: &[Value], i: usize) -> Result<f64, CellError> {
    to_number(&args[i])
}

fn unary(args: &[Value], f: impl Fn(f64) -> f64) -> Value {
    match n(args, 0) {
        Ok(x) => {
            let r = f(x);
            if r.is_finite() {
                Value::Number(r)
            } else {
                Value::Error(CellError::Num)
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn guarded(args: &[Value], f: impl Fn(f64) -> Result<f64, CellError>) -> Value {
    match n(args, 0) {
        Ok(x) => match f(x) {
            Ok(r) if r.is_finite() => Value::Number(r),
            Ok(_) => Value::Error(CellError::Num),
            Err(e) => Value::Error(e),
        },
        Err(e) => Value::Error(e),
    }
}

// --- aggregation -----------------------------------------------------------

fn sum(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => Value::Number(ns.iter().sum()),
        Err(e) => Value::Error(e),
    }
}

fn product(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            if ns.is_empty() {
                Value::Number(0.0)
            } else {
                Value::Number(ns.iter().product())
            }
        }
        Err(e) => Value::Error(e),
    }
}

fn sumsq(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => Value::Number(ns.iter().map(|x| x * x).sum()),
        Err(e) => Value::Error(e),
    }
}

/// Materialize a value to a flat list of scalars for criteria evaluation.
fn flat(ctx: &mut dyn Context, v: &Value) -> Vec<Value> {
    ctx.flatten(v)
}

fn sumif(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let range = flat(ctx, &args[0]);
    let crit = Criteria::parse(&single(&args[1]));
    let sum_range = if args.len() == 3 {
        flat(ctx, &args[2])
    } else {
        range.clone()
    };
    let mut total = 0.0;
    for (i, c) in range.iter().enumerate() {
        if crit.matches(c) {
            if let Some(Value::Number(x)) = sum_range.get(i) {
                total += x;
            } else if let Some(Value::Bool(b)) = sum_range.get(i) {
                total += if *b { 1.0 } else { 0.0 };
            }
        }
    }
    Value::Number(total)
}

fn sumifs(ctx: &mut dyn Context, args: &[Value]) -> Value {
    // args: sum_range, (crit_range, crit)+
    if args.len() < 3 || (args.len() - 1) % 2 != 0 {
        return Value::Error(CellError::Value);
    }
    let sum_range = flat(ctx, &args[0]);
    let mut pairs = Vec::new();
    let mut i = 1;
    while i + 1 < args.len() {
        let rng = flat(ctx, &args[i]);
        let crit = Criteria::parse(&single(&args[i + 1]));
        pairs.push((rng, crit));
        i += 2;
    }
    let mut total = 0.0;
    for (idx, sv) in sum_range.iter().enumerate() {
        let ok = pairs
            .iter()
            .all(|(rng, crit)| rng.get(idx).map(|c| crit.matches(c)).unwrap_or(false));
        if ok {
            if let Value::Number(x) = sv {
                total += x;
            }
        }
    }
    Value::Number(total)
}

fn sumproduct(ctx: &mut dyn Context, args: &[Value]) -> Value {
    let arrays: Vec<Vec<f64>> = args
        .iter()
        .map(|a| {
            flat(ctx, a)
                .iter()
                .map(|v| match v {
                    Value::Number(n) => *n,
                    Value::Bool(b) => {
                        if *b {
                            1.0
                        } else {
                            0.0
                        }
                    }
                    _ => 0.0,
                })
                .collect()
        })
        .collect();
    let len = arrays.first().map(|a| a.len()).unwrap_or(0);
    if arrays.iter().any(|a| a.len() != len) {
        return Value::Error(CellError::Value);
    }
    let mut total = 0.0;
    for i in 0..len {
        let mut prod = 1.0;
        for a in &arrays {
            prod *= a[i];
        }
        total += prod;
    }
    Value::Number(total)
}

fn single(v: &Value) -> Value {
    match v {
        Value::Array(a) => a.data.first().cloned().unwrap_or(Value::Empty),
        other => other.clone(),
    }
}

// --- rounding --------------------------------------------------------------

fn round_to(x: f64, digits: f64, mode: RoundMode) -> f64 {
    let factor = 10f64.powf(digits);
    let scaled = x * factor;
    let rounded = match mode {
        RoundMode::Half => {
            // round half away from zero
            if scaled >= 0.0 {
                (scaled + 0.5).floor()
            } else {
                (scaled - 0.5).ceil()
            }
        }
        RoundMode::Up => {
            if scaled >= 0.0 {
                scaled.ceil()
            } else {
                scaled.floor()
            }
        }
        RoundMode::Down => scaled.trunc(),
    };
    rounded / factor
}

enum RoundMode {
    Half,
    Up,
    Down,
}

fn round(_: &mut dyn Context, a: &[Value]) -> Value {
    bin(a, |x, d| round_to(x, d, RoundMode::Half))
}
fn roundup(_: &mut dyn Context, a: &[Value]) -> Value {
    bin(a, |x, d| round_to(x, d, RoundMode::Up))
}
fn rounddown(_: &mut dyn Context, a: &[Value]) -> Value {
    bin(a, |x, d| round_to(x, d, RoundMode::Down))
}

fn bin(a: &[Value], f: impl Fn(f64, f64) -> f64) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(y)) => {
            let r = f(x, y);
            if r.is_finite() {
                Value::Number(r)
            } else {
                Value::Error(CellError::Num)
            }
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn mround(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(m)) => {
            if m == 0.0 {
                return Value::Number(0.0);
            }
            if (x < 0.0) != (m < 0.0) {
                return Value::Error(CellError::Num);
            }
            Value::Number((x / m).round() * m)
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn trunc(_: &mut dyn Context, a: &[Value]) -> Value {
    let digits = if a.len() == 2 {
        match n(a, 1) {
            Ok(d) => d,
            Err(e) => return Value::Error(e),
        }
    } else {
        0.0
    };
    bin(&[a[0].clone(), Value::Number(digits)], |x, d| {
        round_to(x, d, RoundMode::Down)
    })
}

fn int_fn(_: &mut dyn Context, a: &[Value]) -> Value {
    match n(a, 0) {
        Ok(x) => Value::Number(x.floor()),
        Err(e) => Value::Error(e),
    }
}

fn ceiling_math(_: &mut dyn Context, a: &[Value]) -> Value {
    let x = match n(a, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let sig = if a.len() >= 2 {
        match n(a, 1) {
            Ok(v) => v,
            Err(e) => return Value::Error(e),
        }
    } else {
        1.0
    };
    let mode = if a.len() >= 3 {
        match n(a, 2) {
            Ok(v) => v,
            Err(e) => return Value::Error(e),
        }
    } else {
        0.0
    };
    if sig == 0.0 {
        return Value::Number(0.0);
    }
    let s = sig.abs();
    let r = if x >= 0.0 {
        (x / s).ceil() * s
    } else if mode != 0.0 {
        (x / s).floor() * s
    } else {
        (x / s).ceil() * s
    };
    Value::Number(r)
}

fn floor_math(_: &mut dyn Context, a: &[Value]) -> Value {
    let x = match n(a, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let sig = if a.len() >= 2 {
        match n(a, 1) {
            Ok(v) => v,
            Err(e) => return Value::Error(e),
        }
    } else {
        1.0
    };
    let mode = if a.len() >= 3 {
        match n(a, 2) {
            Ok(v) => v,
            Err(e) => return Value::Error(e),
        }
    } else {
        0.0
    };
    if sig == 0.0 {
        return Value::Number(0.0);
    }
    let s = sig.abs();
    let r = if x >= 0.0 {
        (x / s).floor() * s
    } else if mode != 0.0 {
        (x / s).ceil() * s
    } else {
        (x / s).floor() * s
    };
    Value::Number(r)
}

fn ceiling(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(s)) => {
            if s == 0.0 {
                return Value::Number(0.0);
            }
            if (x > 0.0) && (s < 0.0) {
                return Value::Error(CellError::Num);
            }
            Value::Number((x / s).ceil() * s)
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn floor(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(s)) => {
            if s == 0.0 {
                return Value::Error(CellError::Div0);
            }
            if (x > 0.0) && (s < 0.0) {
                return Value::Error(CellError::Num);
            }
            Value::Number((x / s).floor() * s)
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn ceiling_precise(_: &mut dyn Context, a: &[Value]) -> Value {
    let x = match n(a, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let s = if a.len() >= 2 {
        match n(a, 1) {
            Ok(v) => v.abs(),
            Err(e) => return Value::Error(e),
        }
    } else {
        1.0
    };
    if s == 0.0 {
        return Value::Number(0.0);
    }
    Value::Number((x / s).ceil() * s)
}

fn floor_precise(_: &mut dyn Context, a: &[Value]) -> Value {
    let x = match n(a, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let s = if a.len() >= 2 {
        match n(a, 1) {
            Ok(v) => v.abs(),
            Err(e) => return Value::Error(e),
        }
    } else {
        1.0
    };
    if s == 0.0 {
        return Value::Number(0.0);
    }
    Value::Number((x / s).floor() * s)
}

fn even(_: &mut dyn Context, a: &[Value]) -> Value {
    match n(a, 0) {
        Ok(x) => {
            let r = if x >= 0.0 {
                (x / 2.0).ceil() * 2.0
            } else {
                (x / 2.0).floor() * 2.0
            };
            Value::Number(r)
        }
        Err(e) => Value::Error(e),
    }
}

fn odd(_: &mut dyn Context, a: &[Value]) -> Value {
    match n(a, 0) {
        Ok(x) => {
            if x == 0.0 {
                return Value::Number(1.0);
            }
            let mut r = if x >= 0.0 { x.ceil() } else { x.floor() };
            if (r as i64) % 2 == 0 {
                r += if x >= 0.0 { 1.0 } else { -1.0 };
            }
            Value::Number(r)
        }
        Err(e) => Value::Error(e),
    }
}

// --- basic -----------------------------------------------------------------

fn sign(_: &mut dyn Context, a: &[Value]) -> Value {
    match n(a, 0) {
        Ok(x) => Value::Number(if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            0.0
        }),
        Err(e) => Value::Error(e),
    }
}

fn mod_fn(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(d)) => {
            if d == 0.0 {
                return Value::Error(CellError::Div0);
            }
            // Excel MOD result takes the sign of the divisor.
            let r = x - d * (x / d).floor();
            Value::Number(r)
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn quotient(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(d)) => {
            if d == 0.0 {
                return Value::Error(CellError::Div0);
            }
            Value::Number((x / d).trunc())
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn power(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(y)) => {
            let r = x.powf(y);
            if r.is_finite() {
                Value::Number(r)
            } else {
                Value::Error(CellError::Num)
            }
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn log(_: &mut dyn Context, a: &[Value]) -> Value {
    let x = match n(a, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let base = if a.len() == 2 {
        match n(a, 1) {
            Ok(v) => v,
            Err(e) => return Value::Error(e),
        }
    } else {
        10.0
    };
    if x <= 0.0 || base <= 0.0 || base == 1.0 {
        return Value::Error(CellError::Num);
    }
    Value::Number(x.log(base))
}

fn atan2(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(x), Ok(y)) => {
            if x == 0.0 && y == 0.0 {
                return Value::Error(CellError::Div0);
            }
            Value::Number(y.atan2(x))
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

// --- combinatorics ---------------------------------------------------------

fn fact(_: &mut dyn Context, a: &[Value]) -> Value {
    match n(a, 0) {
        Ok(x) => {
            if x < 0.0 || x >= 171.0 {
                return Value::Error(CellError::Num);
            }
            let k = x.trunc() as u64;
            let mut r = 1.0;
            for i in 2..=k {
                r *= i as f64;
            }
            Value::Number(r)
        }
        Err(e) => Value::Error(e),
    }
}

fn factdouble(_: &mut dyn Context, a: &[Value]) -> Value {
    match n(a, 0) {
        Ok(x) => {
            if x < -1.0 {
                return Value::Error(CellError::Num);
            }
            let k = x.trunc() as i64;
            let mut r = 1.0;
            let mut i = k;
            while i > 1 {
                r *= i as f64;
                i -= 2;
            }
            Value::Number(r)
        }
        Err(e) => Value::Error(e),
    }
}

fn binom(nn: f64, k: f64) -> Option<f64> {
    if nn < 0.0 || k < 0.0 || k > nn {
        return None;
    }
    let (nn, k) = (nn.trunc() as u64, k.trunc() as u64);
    let k = k.min(nn - k);
    let mut r = 1.0;
    for i in 0..k {
        r = r * (nn - i) as f64 / (i + 1) as f64;
    }
    Some(r)
}

fn combin(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(nn), Ok(k)) => match binom(nn, k) {
            Some(r) => Value::Number(r.round()),
            None => Value::Error(CellError::Num),
        },
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn combina(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(nn), Ok(k)) => {
            if nn < 0.0 || k < 0.0 {
                return Value::Error(CellError::Num);
            }
            match binom(nn + k - 1.0, k) {
                Some(r) => Value::Number(r.round()),
                None => Value::Error(CellError::Num),
            }
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn permut(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(nn), Ok(k)) => {
            if nn < 0.0 || k < 0.0 || k > nn {
                return Value::Error(CellError::Num);
            }
            let (nn, k) = (nn.trunc() as u64, k.trunc() as u64);
            let mut r = 1.0;
            for i in 0..k {
                r *= (nn - i) as f64;
            }
            Value::Number(r)
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn permutationa(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(nn), Ok(k)) => {
            if nn < 0.0 || k < 0.0 {
                return Value::Error(CellError::Num);
            }
            Value::Number(nn.trunc().powf(k.trunc()))
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

fn gcd2(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd2(b, a % b) }
}

fn gcd(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            let mut g = 0u64;
            for x in ns {
                if x < 0.0 {
                    return Value::Error(CellError::Num);
                }
                g = gcd2(g, x.trunc() as u64);
            }
            Value::Number(g as f64)
        }
        Err(e) => Value::Error(e),
    }
}

fn lcm(ctx: &mut dyn Context, args: &[Value]) -> Value {
    match collect_numbers(ctx, args, false) {
        Ok(ns) => {
            let mut l = 1u64;
            for x in ns {
                if x < 0.0 {
                    return Value::Error(CellError::Num);
                }
                let v = x.trunc() as u64;
                if v == 0 {
                    return Value::Number(0.0);
                }
                l = l / gcd2(l, v) * v;
            }
            Value::Number(l as f64)
        }
        Err(e) => Value::Error(e),
    }
}

// --- random ----------------------------------------------------------------

thread_local! {
    static RNG_STATE: StdCell<u64> = StdCell::new(seed());
}

fn seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E3779B9);
    nanos | 1
}

fn next_u64() -> u64 {
    RNG_STATE.with(|s| {
        let mut x = s.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        s.set(x);
        x
    })
}

fn next_rand() -> f64 {
    // 53-bit mantissa fraction in [0,1)
    (next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

fn randbetween(_: &mut dyn Context, a: &[Value]) -> Value {
    match (n(a, 0), n(a, 1)) {
        (Ok(lo), Ok(hi)) => {
            let lo = lo.ceil() as i64;
            let hi = hi.floor() as i64;
            if lo > hi {
                return Value::Error(CellError::Num);
            }
            let span = (hi - lo + 1) as u64;
            let v = lo + (next_u64() % span) as i64;
            Value::Number(v as f64)
        }
        (Err(e), _) | (_, Err(e)) => Value::Error(e),
    }
}

// --- base / roman ----------------------------------------------------------

fn base(_: &mut dyn Context, a: &[Value]) -> Value {
    let num = match n(a, 0) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let radix = match n(a, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    let min_len = if a.len() == 3 {
        match n(a, 2) {
            Ok(v) => v as usize,
            Err(e) => return Value::Error(e),
        }
    } else {
        0
    };
    if num < 0.0 || !(2.0..=36.0).contains(&radix) {
        return Value::Error(CellError::Num);
    }
    let mut v = num.trunc() as u64;
    let radix = radix as u64;
    if v == 0 {
        return Value::Text(format!("{:0>1$}", "0", min_len.max(1)));
    }
    let digits = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut out = Vec::new();
    while v > 0 {
        out.push(digits[(v % radix) as usize]);
        v /= radix;
    }
    out.reverse();
    let mut s = String::from_utf8(out).unwrap();
    while s.len() < min_len {
        s.insert(0, '0');
    }
    Value::Text(s)
}

fn decimal(_: &mut dyn Context, a: &[Value]) -> Value {
    let text = match &a[0] {
        Value::Text(s) => s.clone(),
        Value::Number(n) => crate::core::value::format_number_general(*n),
        _ => return Value::Error(CellError::Value),
    };
    let radix = match n(a, 1) {
        Ok(v) => v,
        Err(e) => return Value::Error(e),
    };
    if !(2.0..=36.0).contains(&radix) {
        return Value::Error(CellError::Num);
    }
    let radix = radix as u32;
    match u64::from_str_radix(text.trim().to_uppercase().as_str(), radix) {
        Ok(v) => Value::Number(v as f64),
        Err(_) => Value::Error(CellError::Num),
    }
}

fn arabic(_: &mut dyn Context, a: &[Value]) -> Value {
    let s = match &a[0] {
        Value::Text(s) => s.trim().to_uppercase(),
        _ => return Value::Error(CellError::Value),
    };
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r.to_string()),
        None => (false, s),
    };
    let val = |c: char| match c {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        'C' => 100,
        'D' => 500,
        'M' => 1000,
        _ => 0,
    };
    let chars: Vec<char> = s.chars().collect();
    let mut total = 0i64;
    for i in 0..chars.len() {
        let cur = val(chars[i]);
        if cur == 0 {
            return Value::Error(CellError::Value);
        }
        let next = chars.get(i + 1).map(|c| val(*c)).unwrap_or(0);
        if cur < next {
            total -= cur;
        } else {
            total += cur;
        }
    }
    Value::Number(if neg { -total } else { total } as f64)
}

fn roman(_: &mut dyn Context, a: &[Value]) -> Value {
    let num = match n(a, 0) {
        Ok(v) => v.trunc() as i64,
        Err(e) => return Value::Error(e),
    };
    if !(0..=3999).contains(&num) {
        return Value::Error(CellError::Value);
    }
    let table = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut v = num;
    let mut out = String::new();
    for (val, sym) in table {
        while v >= val {
            out.push_str(sym);
            v -= val;
        }
    }
    Value::Text(out)
}

/// Lanczos approximation of ln(Γ(x)).
pub fn ln_gamma(x: f64) -> f64 {
    const G: f64 = 7.0;
    const C: [f64; 9] = [
        0.999_999_999_999_809_93,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        let pi = std::f64::consts::PI;
        (pi / (pi * x).sin()).ln() - ln_gamma(1.0 - x)
    } else {
        let x = x - 1.0;
        let mut a = C[0];
        let t = x + G + 0.5;
        for (i, &c) in C.iter().enumerate().skip(1) {
            a += c / (x + i as f64);
        }
        0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::formula::functions::testutil::{TestCtx, rng};

    #[test]
    fn sum_and_product() {
        let mut c = TestCtx::new();
        assert_eq!(
            sum(
                &mut c,
                &[Value::Number(1.0), Value::Number(2.0), Value::Number(3.0)]
            ),
            Value::Number(6.0)
        );
        assert_eq!(
            product(&mut c, &[Value::Number(2.0), Value::Number(3.0)]),
            Value::Number(6.0)
        );
    }

    #[test]
    fn sum_ignores_text_in_ranges() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(10.0)),
            (1, 0, Value::Text("x".into())),
            (2, 0, Value::Number(5.0)),
        ]);
        assert_eq!(sum(&mut c, &[rng(0, 0, 2, 0)]), Value::Number(15.0));
    }

    #[test]
    fn rounding() {
        let mut c = TestCtx::new();
        assert_eq!(
            round(&mut c, &[Value::Number(2.5), Value::Number(0.0)]),
            Value::Number(3.0)
        );
        assert_eq!(
            round(&mut c, &[Value::Number(-2.5), Value::Number(0.0)]),
            Value::Number(-3.0)
        );
        assert_eq!(
            round(&mut c, &[Value::Number(3.14159), Value::Number(2.0)]),
            Value::Number(3.14)
        );
        assert_eq!(
            rounddown(&mut c, &[Value::Number(3.99), Value::Number(0.0)]),
            Value::Number(3.0)
        );
    }

    #[test]
    fn mod_and_int() {
        let mut c = TestCtx::new();
        assert_eq!(
            mod_fn(&mut c, &[Value::Number(-3.0), Value::Number(2.0)]),
            Value::Number(1.0)
        );
        assert_eq!(int_fn(&mut c, &[Value::Number(-2.5)]), Value::Number(-3.0));
        assert_eq!(
            mod_fn(&mut c, &[Value::Number(5.0), Value::Number(0.0)]),
            Value::Error(CellError::Div0)
        );
    }

    #[test]
    fn sumif_basic() {
        let mut c = TestCtx::with_cells(&[
            (0, 0, Value::Number(1.0)),
            (1, 0, Value::Number(5.0)),
            (2, 0, Value::Number(10.0)),
        ]);
        let r = sumif(&mut c, &[rng(0, 0, 2, 0), Value::Text(">3".into())]);
        assert_eq!(r, Value::Number(15.0));
    }

    #[test]
    fn fact_and_combin() {
        let mut c = TestCtx::new();
        assert_eq!(fact(&mut c, &[Value::Number(5.0)]), Value::Number(120.0));
        assert_eq!(
            combin(&mut c, &[Value::Number(5.0), Value::Number(2.0)]),
            Value::Number(10.0)
        );
        assert_eq!(
            fact(&mut c, &[Value::Number(-1.0)]),
            Value::Error(CellError::Num)
        );
    }

    #[test]
    fn roman_arabic() {
        let mut c = TestCtx::new();
        assert_eq!(
            roman(&mut c, &[Value::Number(1994.0)]),
            Value::Text("MCMXCIV".into())
        );
        assert_eq!(
            arabic(&mut c, &[Value::Text("MCMXCIV".into())]),
            Value::Number(1994.0)
        );
    }

    #[test]
    fn rand_in_range() {
        let mut c = TestCtx::new();
        for _ in 0..100 {
            if let Value::Number(x) = (|| Value::Number(next_rand()))() {
                assert!((0.0..1.0).contains(&x));
            }
            let v = randbetween(&mut c, &[Value::Number(1.0), Value::Number(6.0)]);
            if let Value::Number(x) = v {
                assert!((1.0..=6.0).contains(&x));
            }
        }
    }
}
