# xls — Excel Function Catalog & Tracker

Exhaustive checklist of **every** Microsoft Excel worksheet function (~480), grouped by
Microsoft's own categories. This is the source of truth for formula coverage; the 3-tier
prioritization in PLAN.md is just the *order* we tackle this list in.

Source: [Excel functions by category](https://support.microsoft.com/en-us/office/excel-functions-by-category-5f91f4e9-7b42-46d2-9bd1-63f26a86c0eb) (verified 2026-06-06).

## Per-function workflow (definition of done)

Each function is implemented **one at a time**. A function is only checked off `[x]` when **all** of:

1. **Implement** — the function in `src/core/formula/functions/<category>.rs`, registered in the dispatch table by name (case-insensitive), with correct arg-count/arity validation and `#VALUE!`/`#NUM!`/`#N/A` error semantics.
2. **Coercion & errors** — argument type coercion (bool↔number, text↔number, empty→0/"") and error propagation match Excel exactly.
3. **Fixture** — a known-answer fixture exists. Two fixture forms:
   - **Inline KAT** (default): `(formula, expected)` pairs in the function's `#[cfg(test)]` module — fast, covers normal + edge + error cases.
   - **Workbook fixture** (when behavior depends on cell layout/ranges/cross-sheet): a small `.xlsx` under `tests/fixtures/formulas/<FUNC>.xlsx` authored in real Excel, with expected results captured as JSON ground truth. This also proves our reader feeds the evaluator correctly.
4. **Test** — KAT test passes; each fixture asserts ≥3 cases: a normal value, an edge case (empty/zero/boundary), and an error path.
5. **Excel parity note** — any intentional deviation (precision, locale, volatility) recorded in a `// PARITY:` comment.

**Volatile functions** (RAND, RANDBETWEEN, RANDARRAY, NOW, TODAY, OFFSET, INDIRECT, INFO, CELL with some args) must be registered in the volatile set so recalc always re-evaluates them.

## Legend

- `[T1]` MVP core — first 30, ship in v0.1
- `[T2]` Essential — common business/text/lookup/date/math
- `[T3]` Extended — full standard coverage
- `[DA]` Dynamic-array / spill — **deferred to post-v1** (PLAN Decision #5). CSE array form may still work.
- `[LAMBDA]` LAMBDA & helpers — deferred to post-v1 (needs closure/iteration machinery)
- `[COMPAT]` Legacy compatibility name — implement as a thin alias to its modern `X.Y` replacement
- `[EXT]` Needs external data/service, pivot cache, or macro/XLL infra — **deferred / stub to `#N/A` or error**, document as unsupported

Count target per tier: T1 = 30 · T2 ≈ 90 · T3 = remainder of standard functions.

---

## Logical (19)

- [ ] `IF` — conditional branch [T1]
- [ ] `AND` — all conditions true [T1]
- [ ] `OR` — any condition true [T1]
- [ ] `NOT` — logical negation [T1]
- [ ] `TRUE` — boolean true [T1]
- [ ] `FALSE` — boolean false [T1]
- [ ] `IFERROR` — value or fallback on error [T1]
- [ ] `IFNA` — value or fallback on #N/A [T2]
- [ ] `IFS` — multiple condition branches [T2]
- [ ] `SWITCH` — match value against cases [T2]
- [ ] `XOR` — exclusive or [T3]
- [ ] `LAMBDA` — define reusable function [LAMBDA]
- [ ] `LET` — bind names in a formula [LAMBDA]
- [ ] `MAP` — map array via lambda [LAMBDA]
- [ ] `REDUCE` — fold array via lambda [LAMBDA]
- [ ] `SCAN` — running fold via lambda [LAMBDA]
- [ ] `BYROW` — apply lambda per row [LAMBDA]
- [ ] `BYCOL` — apply lambda per column [LAMBDA]
- [ ] `MAKEARRAY` — build array via lambda [LAMBDA]

## Math & Trigonometry (~80)

- [ ] `SUM` — add numbers [T1]
- [ ] `SUMIF` — conditional sum [T2]
- [ ] `SUMIFS` — multi-condition sum [T2]
- [ ] `SUMPRODUCT` — sum of products [T2]
- [ ] `ROUND` — round to digits [T1]
- [ ] `ROUNDUP` — round away from zero [T2]
- [ ] `ROUNDDOWN` — round toward zero [T2]
- [ ] `ABS` — absolute value [T1]
- [ ] `MOD` — remainder [T1]
- [ ] `INT` — floor to integer [T1]
- [ ] `TRUNC` — truncate decimals [T2]
- [ ] `POWER` — exponentiation [T2]
- [ ] `SQRT` — square root [T2]
- [ ] `EXP` — e^x [T2]
- [ ] `LN` — natural log [T2]
- [ ] `LOG` — log to base [T2]
- [ ] `LOG10` — log base 10 [T2]
- [ ] `SIGN` — sign of number [T2]
- [ ] `PRODUCT` — multiply numbers [T2]
- [ ] `QUOTIENT` — integer division [T3]
- [ ] `MROUND` — round to multiple [T2]
- [ ] `CEILING.MATH` — round up to multiple [T2]
- [ ] `FLOOR.MATH` — round down to multiple [T2]
- [ ] `CEILING` — round up to multiple (legacy) [T3]
- [ ] `FLOOR` — round down to multiple (legacy) [T3]
- [ ] `CEILING.PRECISE` — round up, sign-agnostic [T3]
- [ ] `FLOOR.PRECISE` — round down, sign-agnostic [T3]
- [ ] `ISO.CEILING` — ISO round up [T3]
- [ ] `EVEN` — round up to even [T3]
- [ ] `ODD` — round up to odd [T3]
- [ ] `PI` — π constant [T3]
- [ ] `SQRTPI` — sqrt of n·π [T3]
- [ ] `RAND` — random 0–1 [T3] (volatile)
- [ ] `RANDBETWEEN` — random integer in range [T3] (volatile)
- [ ] `RANDARRAY` — random array [DA] (volatile)
- [ ] `SIN` — sine [T3]
- [ ] `COS` — cosine [T3]
- [ ] `TAN` — tangent [T3]
- [ ] `ASIN` — arcsine [T3]
- [ ] `ACOS` — arccosine [T3]
- [ ] `ATAN` — arctangent [T3]
- [ ] `ATAN2` — arctangent of x,y [T3]
- [ ] `SINH` — hyperbolic sine [T3]
- [ ] `COSH` — hyperbolic cosine [T3]
- [ ] `TANH` — hyperbolic tangent [T3]
- [ ] `ASINH` — inverse hyperbolic sine [T3]
- [ ] `ACOSH` — inverse hyperbolic cosine [T3]
- [ ] `ATANH` — inverse hyperbolic tangent [T3]
- [ ] `SEC` — secant [T3]
- [ ] `CSC` — cosecant [T3]
- [ ] `COT` — cotangent [T3]
- [ ] `SECH` — hyperbolic secant [T3]
- [ ] `CSCH` — hyperbolic cosecant [T3]
- [ ] `COTH` — hyperbolic cotangent [T3]
- [ ] `ACOT` — arccotangent [T3]
- [ ] `ACOTH` — inverse hyperbolic cotangent [T3]
- [ ] `DEGREES` — radians→degrees [T3]
- [ ] `RADIANS` — degrees→radians [T3]
- [ ] `FACT` — factorial [T3]
- [ ] `FACTDOUBLE` — double factorial [T3]
- [ ] `COMBIN` — combinations [T3]
- [ ] `COMBINA` — combinations with repetition [T3]
- [ ] `MULTINOMIAL` — multinomial coefficient [T3]
- [ ] `GCD` — greatest common divisor [T3]
- [ ] `LCM` — least common multiple [T3]
- [ ] `BASE` — convert to text in base [T3]
- [ ] `DECIMAL` — parse text in base [T3]
- [ ] `ARABIC` — Roman→arabic [T3]
- [ ] `ROMAN` — arabic→Roman [T3]
- [ ] `SUMSQ` — sum of squares [T3]
- [ ] `SUMX2MY2` — Σ(x²−y²) [T3]
- [ ] `SUMX2PY2` — Σ(x²+y²) [T3]
- [ ] `SUMXMY2` — Σ(x−y)² [T3]
- [ ] `SERIESSUM` — power series sum [T3]
- [ ] `SUBTOTAL` — aggregate ignoring filtered/nested [T2]
- [ ] `AGGREGATE` — aggregate with error/hidden options [T3]
- [ ] `MDETERM` — matrix determinant [T3]
- [ ] `MINVERSE` — matrix inverse [T3]
- [ ] `MMULT` — matrix multiply [T3]
- [ ] `MUNIT` — identity matrix [T3]
- [ ] `SEQUENCE` — generate sequence array [DA]
- [ ] `PERCENTOF` — percent of total [T3]

## Statistical (~110)

- [ ] `AVERAGE` — mean [T1]
- [ ] `MIN` — minimum [T1]
- [ ] `MAX` — maximum [T1]
- [ ] `COUNT` — count numbers [T1]
- [ ] `COUNTA` — count non-empty [T1]
- [ ] `COUNTBLANK` — count blanks [T2]
- [ ] `COUNTIF` — conditional count [T2]
- [ ] `COUNTIFS` — multi-condition count [T2]
- [ ] `AVERAGEIF` — conditional mean [T2]
- [ ] `AVERAGEIFS` — multi-condition mean [T2]
- [ ] `AVERAGEA` — mean incl. text/bool [T3]
- [ ] `MAXA` — max incl. text/bool [T3]
- [ ] `MINA` — min incl. text/bool [T3]
- [ ] `MAXIFS` — conditional max [T2]
- [ ] `MINIFS` — conditional min [T2]
- [ ] `MEDIAN` — median [T2]
- [ ] `MODE.SNGL` — most frequent [T3]
- [ ] `MODE.MULT` — multiple modes [DA]
- [ ] `LARGE` — k-th largest [T2]
- [ ] `SMALL` — k-th smallest [T2]
- [ ] `RANK.EQ` — rank (ties equal) [T2]
- [ ] `RANK.AVG` — rank (ties averaged) [T3]
- [ ] `STDEV.S` — sample std dev [T2]
- [ ] `STDEV.P` — population std dev [T2]
- [ ] `STDEVA` — sample std dev incl. text/bool [T3]
- [ ] `STDEVPA` — population std dev incl. text/bool [T3]
- [ ] `VAR.S` — sample variance [T2]
- [ ] `VAR.P` — population variance [T2]
- [ ] `VARA` — sample variance incl. text/bool [T3]
- [ ] `VARPA` — population variance incl. text/bool [T3]
- [ ] `AVEDEV` — mean absolute deviation [T3]
- [ ] `DEVSQ` — sum of squared deviations [T3]
- [ ] `GEOMEAN` — geometric mean [T3]
- [ ] `HARMEAN` — harmonic mean [T3]
- [ ] `TRIMMEAN` — trimmed mean [T3]
- [ ] `KURT` — kurtosis [T3]
- [ ] `SKEW` — skewness [T3]
- [ ] `SKEW.P` — population skewness [T3]
- [ ] `STANDARDIZE` — normalized z-value [T3]
- [ ] `CORREL` — correlation coefficient [T3]
- [ ] `PEARSON` — Pearson correlation [T3]
- [ ] `RSQ` — r² [T3]
- [ ] `COVARIANCE.P` — population covariance [T3]
- [ ] `COVARIANCE.S` — sample covariance [T3]
- [ ] `SLOPE` — regression slope [T3]
- [ ] `INTERCEPT` — regression intercept [T3]
- [ ] `STEYX` — std error of regression [T3]
- [ ] `FORECAST.LINEAR` — linear forecast [T3]
- [ ] `TREND` — linear trend array [DA]
- [ ] `GROWTH` — exponential trend array [DA]
- [ ] `LINEST` — linear regression stats array [DA]
- [ ] `LOGEST` — exponential regression stats array [DA]
- [ ] `FORECAST.ETS` — exponential smoothing forecast [T3]
- [ ] `FORECAST.ETS.CONFINT` — ETS confidence interval [T3]
- [ ] `FORECAST.ETS.SEASONALITY` — ETS seasonality [T3]
- [ ] `FORECAST.ETS.STAT` — ETS statistics [T3]
- [ ] `FREQUENCY` — histogram bin counts [DA]
- [ ] `PROB` — probability in range [T3]
- [ ] `PERCENTILE.INC` — percentile inclusive [T3]
- [ ] `PERCENTILE.EXC` — percentile exclusive [T3]
- [ ] `PERCENTRANK.INC` — percent rank inclusive [T3]
- [ ] `PERCENTRANK.EXC` — percent rank exclusive [T3]
- [ ] `QUARTILE.INC` — quartile inclusive [T3]
- [ ] `QUARTILE.EXC` — quartile exclusive [T3]
- [ ] `PERMUT` — permutations [T3]
- [ ] `PERMUTATIONA` — permutations with repetition [T3]
- [ ] `BINOM.DIST` — binomial distribution [T3]
- [ ] `BINOM.DIST.RANGE` — binomial range probability [T3]
- [ ] `BINOM.INV` — binomial inverse [T3]
- [ ] `NEGBINOM.DIST` — negative binomial [T3]
- [ ] `HYPGEOM.DIST` — hypergeometric [T3]
- [ ] `POISSON.DIST` — Poisson [T3]
- [ ] `EXPON.DIST` — exponential [T3]
- [ ] `NORM.DIST` — normal distribution [T3]
- [ ] `NORM.INV` — normal inverse [T3]
- [ ] `NORM.S.DIST` — standard normal [T3]
- [ ] `NORM.S.INV` — standard normal inverse [T3]
- [ ] `LOGNORM.DIST` — lognormal [T3]
- [ ] `LOGNORM.INV` — lognormal inverse [T3]
- [ ] `GAMMA` — gamma function [T3]
- [ ] `GAMMA.DIST` — gamma distribution [T3]
- [ ] `GAMMA.INV` — gamma inverse [T3]
- [ ] `GAMMALN` — ln gamma [T3]
- [ ] `GAMMALN.PRECISE` — ln gamma precise [T3]
- [ ] `BETA.DIST` — beta distribution [T3]
- [ ] `BETA.INV` — beta inverse [T3]
- [ ] `CHISQ.DIST` — chi-squared [T3]
- [ ] `CHISQ.DIST.RT` — chi-squared right tail [T3]
- [ ] `CHISQ.INV` — chi-squared inverse [T3]
- [ ] `CHISQ.INV.RT` — chi-squared inverse right [T3]
- [ ] `CHISQ.TEST` — chi-squared test [T3]
- [ ] `F.DIST` — F distribution [T3]
- [ ] `F.DIST.RT` — F right tail [T3]
- [ ] `F.INV` — F inverse [T3]
- [ ] `F.INV.RT` — F inverse right [T3]
- [ ] `F.TEST` — F test [T3]
- [ ] `T.DIST` — t distribution [T3]
- [ ] `T.DIST.2T` — t two-tailed [T3]
- [ ] `T.DIST.RT` — t right tail [T3]
- [ ] `T.INV` — t inverse [T3]
- [ ] `T.INV.2T` — t inverse two-tailed [T3]
- [ ] `T.TEST` — t test [T3]
- [ ] `Z.TEST` — z test [T3]
- [ ] `CONFIDENCE.NORM` — normal confidence interval [T3]
- [ ] `CONFIDENCE.T` — t confidence interval [T3]
- [ ] `WEIBULL.DIST` — Weibull [T3]
- [ ] `FISHER` — Fisher transform [T3]
- [ ] `FISHERINV` — inverse Fisher [T3]
- [ ] `GAUSS` — std normal minus 0.5 [T3]
- [ ] `PHI` — std normal density [T3]

## Text (~50)

- [ ] `CONCAT` — join text [T1]
- [ ] `CONCATENATE` — join text (legacy) [T1] [COMPAT]
- [ ] `TEXTJOIN` — join with delimiter [T2]
- [ ] `LEN` — string length [T1]
- [ ] `LEFT` — leftmost chars [T1]
- [ ] `RIGHT` — rightmost chars [T1]
- [ ] `MID` — substring [T1]
- [ ] `TRIM` — collapse spaces [T1]
- [ ] `UPPER` — uppercase [T1]
- [ ] `LOWER` — lowercase [T1]
- [ ] `PROPER` — title case [T2]
- [ ] `FIND` — case-sensitive locate [T2]
- [ ] `SEARCH` — case-insensitive locate [T2]
- [ ] `SUBSTITUTE` — replace text by match [T2]
- [ ] `REPLACE` — replace text by position [T2]
- [ ] `REPT` — repeat text [T2]
- [ ] `TEXT` — format number as text [T2]
- [ ] `VALUE` — text→number [T2]
- [ ] `NUMBERVALUE` — locale-aware text→number [T3]
- [ ] `FIXED` — number→fixed-decimal text [T3]
- [ ] `DOLLAR` — number→currency text [T3]
- [ ] `EXACT` — case-sensitive compare [T3]
- [ ] `CHAR` — code→character [T3]
- [ ] `CODE` — character→code [T3]
- [ ] `UNICHAR` — Unicode code→char [T3]
- [ ] `UNICODE` — char→Unicode code [T3]
- [ ] `CLEAN` — strip non-printables [T3]
- [ ] `T` — return text or "" [T3]
- [ ] `TEXTBEFORE` — text before delimiter [T2]
- [ ] `TEXTAFTER` — text after delimiter [T2]
- [ ] `TEXTSPLIT` — split to array [DA]
- [ ] `ARRAYTOTEXT` — array→text [T3]
- [ ] `VALUETOTEXT` — value→text [T3]
- [ ] `REGEXTEST` — regex match test [T3]
- [ ] `REGEXEXTRACT` — regex extract [T3]
- [ ] `REGEXREPLACE` — regex replace [T3]
- [ ] `LEFTB` — leftmost bytes (DBCS) [T3]
- [ ] `RIGHTB` — rightmost bytes (DBCS) [T3]
- [ ] `MIDB` — substring by bytes (DBCS) [T3]
- [ ] `LENB` — byte length (DBCS) [T3]
- [ ] `FINDB` — locate by bytes (DBCS) [T3]
- [ ] `SEARCHB` — locate by bytes (DBCS) [T3]
- [ ] `REPLACEB` — replace by bytes (DBCS) [T3]
- [ ] `ASC` — full-width→half-width [EXT]
- [ ] `DBCS` — half-width→full-width [EXT]
- [ ] `PHONETIC` — extract furigana [EXT]
- [ ] `BAHTTEXT` — number→Thai baht text [EXT]
- [ ] `DETECTLANGUAGE` — detect language [EXT]
- [ ] `TRANSLATE` — machine translate [EXT]

## Lookup & Reference (~40)

- [ ] `VLOOKUP` — vertical lookup [T2]
- [ ] `HLOOKUP` — horizontal lookup [T2]
- [ ] `XLOOKUP` — modern lookup [T2]
- [ ] `LOOKUP` — vector/array lookup [T3]
- [ ] `INDEX` — value at row/col [T2]
- [ ] `MATCH` — position of value [T2]
- [ ] `XMATCH` — modern position lookup [T3]
- [ ] `CHOOSE` — pick by index [T2]
- [ ] `OFFSET` — shifted reference [T2] (volatile)
- [ ] `INDIRECT` — reference from text [T2] (volatile)
- [ ] `ADDRESS` — build address text [T2]
- [ ] `ROW` — row number [T1]
- [ ] `COLUMN` — column number [T2]
- [ ] `ROWS` — count rows [T2]
- [ ] `COLUMNS` — count columns [T2]
- [ ] `AREAS` — count areas in ref [T3]
- [ ] `TRANSPOSE` — flip rows/cols [DA]
- [ ] `HYPERLINK` — clickable link [T3]
- [ ] `FORMULATEXT` — formula as text [T3]
- [ ] `SORT` — sort array [DA]
- [ ] `SORTBY` — sort by keys [DA]
- [ ] `UNIQUE` — distinct values [DA]
- [ ] `FILTER` — filter array [DA]
- [ ] `VSTACK` — stack vertically [DA]
- [ ] `HSTACK` — stack horizontally [DA]
- [ ] `TOROW` — array→single row [DA]
- [ ] `TOCOL` — array→single column [DA]
- [ ] `WRAPROWS` — wrap into rows [DA]
- [ ] `WRAPCOLS` — wrap into columns [DA]
- [ ] `TAKE` — take rows/cols [DA]
- [ ] `DROP` — drop rows/cols [DA]
- [ ] `EXPAND` — pad array to size [DA]
- [ ] `CHOOSEROWS` — pick rows [DA]
- [ ] `CHOOSECOLS` — pick columns [DA]
- [ ] `TRIMRANGE` — trim blank edges [DA]
- [ ] `GETPIVOTDATA` — read pivot table [EXT]
- [ ] `GROUPBY` — group/aggregate array [DA] [EXT]
- [ ] `PIVOTBY` — pivot array [DA] [EXT]
- [ ] `IMAGE` — image from URL [EXT]
- [ ] `RTD` — real-time data [EXT]

## Date & Time (25)

- [ ] `TODAY` — current date [T1] (volatile)
- [ ] `NOW` — current date-time [T1] (volatile)
- [ ] `DATE` — build date [T2]
- [ ] `TIME` — build time [T2]
- [ ] `YEAR` — extract year [T2]
- [ ] `MONTH` — extract month [T2]
- [ ] `DAY` — extract day [T2]
- [ ] `HOUR` — extract hour [T2]
- [ ] `MINUTE` — extract minute [T2]
- [ ] `SECOND` — extract second [T2]
- [ ] `WEEKDAY` — day of week [T2]
- [ ] `WEEKNUM` — week of year [T3]
- [ ] `ISOWEEKNUM` — ISO week number [T3]
- [ ] `DATEVALUE` — text→date serial [T2]
- [ ] `TIMEVALUE` — text→time serial [T2]
- [ ] `DATEDIF` — date difference [T2]
- [ ] `DAYS` — days between dates [T2]
- [ ] `DAYS360` — 360-day difference [T3]
- [ ] `EDATE` — months offset [T2]
- [ ] `EOMONTH` — end of month [T2]
- [ ] `YEARFRAC` — fraction of year [T3]
- [ ] `WORKDAY` — add working days [T3]
- [ ] `WORKDAY.INTL` — add working days, custom weekend [T3]
- [ ] `NETWORKDAYS` — count working days [T3]
- [ ] `NETWORKDAYS.INTL` — count working days, custom weekend [T3]

## Financial (~55)

- [ ] `PMT` — loan payment [T3]
- [ ] `IPMT` — interest portion [T3]
- [ ] `PPMT` — principal portion [T3]
- [ ] `FV` — future value [T3]
- [ ] `PV` — present value [T3]
- [ ] `NPV` — net present value [T3]
- [ ] `XNPV` — NPV with dates [T3]
- [ ] `IRR` — internal rate of return [T3]
- [ ] `XIRR` — IRR with dates [T3]
- [ ] `MIRR` — modified IRR [T3]
- [ ] `RATE` — interest rate [T3]
- [ ] `NPER` — number of periods [T3]
- [ ] `ISPMT` — interest of straight-line loan [T3]
- [ ] `RRI` — equivalent interest rate [T3]
- [ ] `PDURATION` — periods to reach value [T3]
- [ ] `FVSCHEDULE` — FV with varying rates [T3]
- [ ] `SLN` — straight-line depreciation [T3]
- [ ] `SYD` — sum-of-years depreciation [T3]
- [ ] `DB` — fixed-declining depreciation [T3]
- [ ] `DDB` — double-declining depreciation [T3]
- [ ] `VDB` — variable declining depreciation [T3]
- [ ] `AMORDEGRC` — French depreciation (coeff) [T3]
- [ ] `AMORLINC` — French depreciation (linear) [T3]
- [ ] `EFFECT` — effective annual rate [T3]
- [ ] `NOMINAL` — nominal annual rate [T3]
- [ ] `DOLLARDE` — fractional→decimal dollar [T3]
- [ ] `DOLLARFR` — decimal→fractional dollar [T3]
- [ ] `ACCRINT` — accrued interest (periodic) [T3]
- [ ] `ACCRINTM` — accrued interest (maturity) [T3]
- [ ] `COUPDAYBS` — coupon days before settlement [T3]
- [ ] `COUPDAYS` — coupon period days [T3]
- [ ] `COUPDAYSNC` — coupon days to next [T3]
- [ ] `COUPNCD` — next coupon date [T3]
- [ ] `COUPNUM` — number of coupons [T3]
- [ ] `COUPPCD` — previous coupon date [T3]
- [ ] `CUMIPMT` — cumulative interest [T3]
- [ ] `CUMPRINC` — cumulative principal [T3]
- [ ] `DISC` — bond discount rate [T3]
- [ ] `DURATION` — Macaulay duration [T3]
- [ ] `MDURATION` — modified duration [T3]
- [ ] `INTRATE` — security interest rate [T3]
- [ ] `PRICE` — bond price [T3]
- [ ] `PRICEDISC` — discounted security price [T3]
- [ ] `PRICEMAT` — price, interest at maturity [T3]
- [ ] `RECEIVED` — amount received at maturity [T3]
- [ ] `YIELD` — bond yield [T3]
- [ ] `YIELDDISC` — discounted security yield [T3]
- [ ] `YIELDMAT` — yield, interest at maturity [T3]
- [ ] `ODDFPRICE` — odd first period price [T3]
- [ ] `ODDFYIELD` — odd first period yield [T3]
- [ ] `ODDLPRICE` — odd last period price [T3]
- [ ] `ODDLYIELD` — odd last period yield [T3]
- [ ] `TBILLEQ` — T-bill bond-equivalent yield [T3]
- [ ] `TBILLPRICE` — T-bill price [T3]
- [ ] `TBILLYIELD` — T-bill yield [T3]

## Information (22)

- [ ] `ISBLANK` — is empty [T1]
- [ ] `ISERROR` — is any error [T1]
- [ ] `ISERR` — is error except #N/A [T2]
- [ ] `ISNA` — is #N/A [T2]
- [ ] `ISNUMBER` — is number [T1]
- [ ] `ISTEXT` — is text [T1]
- [ ] `ISNONTEXT` — is not text [T3]
- [ ] `ISLOGICAL` — is boolean [T3]
- [ ] `ISREF` — is reference [T3]
- [ ] `ISFORMULA` — cell has formula [T3]
- [ ] `ISEVEN` — is even [T3]
- [ ] `ISODD` — is odd [T3]
- [ ] `ISOMITTED` — lambda arg omitted [LAMBDA]
- [ ] `N` — coerce to number [T3]
- [ ] `NA` — return #N/A [T2]
- [ ] `TYPE` — type code of value [T3]
- [ ] `ERROR.TYPE` — error code [T3]
- [ ] `CELL` — cell info [T3] (volatile w/ some args)
- [ ] `INFO` — environment info [T3] (volatile)
- [ ] `SHEET` — sheet number [T3]
- [ ] `SHEETS` — count sheets [T3]
- [ ] `STOCKHISTORY` — historical stock data [EXT]

## Engineering (~54)

- [ ] `CONVERT` — unit conversion [T3]
- [ ] `DELTA` — Kronecker delta [T3]
- [ ] `GESTEP` — step threshold [T3]
- [ ] `BIN2DEC` — binary→decimal [T3]
- [ ] `BIN2HEX` — binary→hex [T3]
- [ ] `BIN2OCT` — binary→octal [T3]
- [ ] `DEC2BIN` — decimal→binary [T3]
- [ ] `DEC2HEX` — decimal→hex [T3]
- [ ] `DEC2OCT` — decimal→octal [T3]
- [ ] `HEX2BIN` — hex→binary [T3]
- [ ] `HEX2DEC` — hex→decimal [T3]
- [ ] `HEX2OCT` — hex→octal [T3]
- [ ] `OCT2BIN` — octal→binary [T3]
- [ ] `OCT2DEC` — octal→decimal [T3]
- [ ] `OCT2HEX` — octal→hex [T3]
- [ ] `BITAND` — bitwise and [T3]
- [ ] `BITOR` — bitwise or [T3]
- [ ] `BITXOR` — bitwise xor [T3]
- [ ] `BITLSHIFT` — bit shift left [T3]
- [ ] `BITRSHIFT` — bit shift right [T3]
- [ ] `COMPLEX` — build complex number [T3]
- [ ] `IMABS` — complex modulus [T3]
- [ ] `IMAGINARY` — imaginary part [T3]
- [ ] `IMREAL` — real part [T3]
- [ ] `IMARGUMENT` — complex argument [T3]
- [ ] `IMCONJUGATE` — complex conjugate [T3]
- [ ] `IMSUM` — add complex [T3]
- [ ] `IMSUB` — subtract complex [T3]
- [ ] `IMPRODUCT` — multiply complex [T3]
- [ ] `IMDIV` — divide complex [T3]
- [ ] `IMPOWER` — complex power [T3]
- [ ] `IMSQRT` — complex sqrt [T3]
- [ ] `IMEXP` — complex exp [T3]
- [ ] `IMLN` — complex ln [T3]
- [ ] `IMLOG10` — complex log10 [T3]
- [ ] `IMLOG2` — complex log2 [T3]
- [ ] `IMSIN` — complex sine [T3]
- [ ] `IMCOS` — complex cosine [T3]
- [ ] `IMTAN` — complex tangent [T3]
- [ ] `IMSINH` — complex sinh [T3]
- [ ] `IMCOSH` — complex cosh [T3]
- [ ] `IMSEC` — complex secant [T3]
- [ ] `IMCSC` — complex cosecant [T3]
- [ ] `IMCOT` — complex cotangent [T3]
- [ ] `IMSECH` — complex hyperbolic secant [T3]
- [ ] `IMCSCH` — complex hyperbolic cosecant [T3]
- [ ] `ERF` — error function [T3]
- [ ] `ERF.PRECISE` — error function (precise) [T3]
- [ ] `ERFC` — complementary error function [T3]
- [ ] `ERFC.PRECISE` — complementary erf (precise) [T3]
- [ ] `BESSELI` — modified Bessel I [T3]
- [ ] `BESSELJ` — Bessel J [T3]
- [ ] `BESSELK` — modified Bessel K [T3]
- [ ] `BESSELY` — Bessel Y [T3]

## Database (12)

- [ ] `DSUM` — sum matching records [T3]
- [ ] `DAVERAGE` — average matching records [T3]
- [ ] `DCOUNT` — count numeric matching [T3]
- [ ] `DCOUNTA` — count non-blank matching [T3]
- [ ] `DMAX` — max matching [T3]
- [ ] `DMIN` — min matching [T3]
- [ ] `DGET` — single matching value [T3]
- [ ] `DPRODUCT` — product matching [T3]
- [ ] `DSTDEV` — sample std dev matching [T3]
- [ ] `DSTDEVP` — population std dev matching [T3]
- [ ] `DVAR` — sample variance matching [T3]
- [ ] `DVARP` — population variance matching [T3]

## Compatibility — legacy aliases (~41) [COMPAT]

Implement each as a thin alias delegating to its modern replacement (parity-tested against the legacy name).

- [ ] `RANK` → `RANK.EQ`
- [ ] `MODE` → `MODE.SNGL`
- [ ] `STDEV` → `STDEV.S`
- [ ] `STDEVP` → `STDEV.P`
- [ ] `VAR` → `VAR.S`
- [ ] `VARP` → `VAR.P`
- [ ] `PERCENTILE` → `PERCENTILE.INC`
- [ ] `QUARTILE` → `QUARTILE.INC`
- [ ] `PERCENTRANK` → `PERCENTRANK.INC`
- [ ] `COVAR` → `COVARIANCE.P`
- [ ] `FORECAST` → `FORECAST.LINEAR`
- [ ] `NORMDIST` → `NORM.DIST`
- [ ] `NORMINV` → `NORM.INV`
- [ ] `NORMSDIST` → `NORM.S.DIST`
- [ ] `NORMSINV` → `NORM.S.INV`
- [ ] `LOGNORMDIST` → `LOGNORM.DIST`
- [ ] `LOGINV` → `LOGNORM.INV`
- [ ] `BETADIST` → `BETA.DIST`
- [ ] `BETAINV` → `BETA.INV`
- [ ] `GAMMADIST` → `GAMMA.DIST`
- [ ] `GAMMAINV` → `GAMMA.INV`
- [ ] `BINOMDIST` → `BINOM.DIST`
- [ ] `NEGBINOMDIST` → `NEGBINOM.DIST`
- [ ] `HYPGEOMDIST` → `HYPGEOM.DIST`
- [ ] `POISSON` → `POISSON.DIST`
- [ ] `EXPONDIST` → `EXPON.DIST`
- [ ] `WEIBULL` → `WEIBULL.DIST`
- [ ] `CHIDIST` → `CHISQ.DIST.RT`
- [ ] `CHIINV` → `CHISQ.INV.RT`
- [ ] `CHITEST` → `CHISQ.TEST`
- [ ] `FDIST` → `F.DIST.RT`
- [ ] `FINV` → `F.INV.RT`
- [ ] `FTEST` → `F.TEST`
- [ ] `TDIST` → `T.DIST.2T` / `T.DIST.RT` (tails arg)
- [ ] `TINV` → `T.INV.2T`
- [ ] `TTEST` → `T.TEST`
- [ ] `ZTEST` → `Z.TEST`
- [ ] `CONFIDENCE` → `CONFIDENCE.NORM`
- [ ] `CRITBINOM` → `BINOM.INV`
- [ ] `CEILING` (legacy semantics) → `CEILING` (kept distinct, listed in Math)
- [ ] `FLOOR` (legacy semantics) → `FLOOR` (kept distinct, listed in Math)

## Cube (7) [EXT]

Require an OLAP/Power Pivot data model — **not supported**; stub to `#N/A` and document.

- [ ] `CUBEVALUE` [EXT]
- [ ] `CUBEMEMBER` [EXT]
- [ ] `CUBESET` [EXT]
- [ ] `CUBESETCOUNT` [EXT]
- [ ] `CUBERANKEDMEMBER` [EXT]
- [ ] `CUBEMEMBERPROPERTY` [EXT]
- [ ] `CUBEKPIMEMBER` [EXT]

## Web (3) [EXT]

Require network access — gate behind a feature/flag; default to `#VALUE!`/unsupported.

- [ ] `WEBSERVICE` — HTTP GET [EXT]
- [ ] `FILTERXML` — XPath over XML [EXT] (implementable offline; pair with WEBSERVICE)
- [ ] `ENCODEURL` — URL-encode text [T3] (pure, implement normally)

## User-defined / Add-in (3) — out of scope

- [ ] `CALL` — call DLL/code resource [EXT] (XLL infra — not supported)
- [ ] `REGISTER.ID` — registered function ID [EXT] (XLL infra — not supported)
- [ ] `EUROCONVERT` — euro currency conversion [T3] (fixed legacy rates — implementable)

---

## Coverage summary

| Category | Count | Notes |
|----------|-------|-------|
| Logical | 19 | 7 deferred ([LAMBDA]) |
| Math & trig | ~80 | 3 deferred ([DA]) |
| Statistical | ~110 | several [DA] array forms |
| Text | ~50 | 6 [EXT] (locale/CJK/translate) |
| Lookup & reference | ~40 | many [DA] spill functions |
| Date & time | 25 | full coverage planned |
| Financial | ~55 | all T3 |
| Information | 22 | 1 [EXT] |
| Engineering | ~54 | all T3 |
| Database | 12 | all T3 |
| Compatibility | ~41 | aliases to modern names |
| Cube | 7 | [EXT] not supported |
| Web | 3 | mostly [EXT] |
| UDF/Add-in | 3 | mostly out of scope |

**Standard implementable target:** ~440 functions. **Deferred ([DA]/[LAMBDA]):** ~45 (post-v1). **Unsupported ([EXT] cube/web/XLL/pivot/stock):** ~20.
