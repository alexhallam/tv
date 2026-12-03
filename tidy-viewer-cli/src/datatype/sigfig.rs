use core::str;

// The general logic and return values in this file were learned from the GNU R package pillar in the sigfig.R file.
// A special thanks to the great code quality from Hadley Wickham, Jim Hester, and krlmlr
//
// Format numbers in decimal notation
//
// This formatting system is designed to make it as easy as possible to
// compare columns of numbers.
//
// DecimalSplitsList
//  val: f64, - the given float
//  sigfig: i64, - the given sigfigs (default of 3)
//  neg: bool, - Is a negative needed
//  lhs: String, - Left-hand-side of decimal string
//  rhs: f64, - Right-hand-side budget after spending the lhs digits
//  dec: bool, - should the decimal be included in the print
//
//
//
//                                                                lhs == 0.0
//                                   True                            │                            False            100.0
//                    0.001        ┌─────────────────────────────────┴──────────────────────────────────┐          123.450
//                   -0.12345      │                                                                    │          123456.0
//                   -0.01         │                                                       1 +log10(lhs) >= sigfig
//                                 │                          True                                      │               False
//          n = ((floor(log10(abs(x))) + 1 - sigfig)          ┌─────────────────────────────────────────┴────────────────────┐
//          r =(10^n) * round(x / (10^n))                     │                                                              │
//          return r                                     rhs > 0.0                                                     has negative
//                                 True                       │          False                       True                    │              False
//                                 ┌──────────────────────────┴───────────────┐                         ┌────────────────────┴──────────────┐
//                                 │                                          │                         │                                   │
//                           has negative                                 has negative               concatonate:                     concatonate:
//                                 │                                          │                      (-)                              (lhs)
//                     ┌───────────┴─────────────┐                 ┌──────────┴─────────┐            (lhs)                            (point)
//                     │                         │                 │                    │            (point)                          + sigfig - log10(lhs) from rhs
//                     │                         │                                                   + sigfig - log10(lhs) from rhs
//                     │                         │              concatonate:    concatonate:         (-12.345 -> -12.3)               (12.345 ->  12.3)
//                     │                         │              (-)             (lhs)                (-1.1 -> -1.10)                  (1.1 -> 1.10)
//                     │                         │              (lhs)
//                     │                         │                              (1234.0 -> 1234)
//                                                         (-1234.0 -> -1234)
//            concatonate:           concatonate:
//            (-)                    (lhs)
//            (lhs)                  (point)
//            (point)
//            (-123.45 -> -123.)   (1234.50 -> 1234.)
//
//

pub struct DecimalSplits {
    pub val: f64,
    pub sigfig: i64,
}

impl DecimalSplits {
    pub fn value(&self) -> f64 {
        self.val
    }
    pub fn sig_fig(&self) -> i64 {
        self.sigfig
    }
    pub fn neg(&self) -> bool {
        is_neg(self.val)
    }
    pub fn lhs(&self) -> f64 {
        get_lhs(self.val)
    }
    pub fn rhs(&self) -> f64 {
        get_rhs(self.val)
    }
    //pub fn dec(&self) -> bool {
    //    is_decimal(self.val)
    //}
    pub fn final_string(&self) -> String {
        get_final_string(
            self.value(),
            self.lhs(),
            self.rhs(),
            self.neg(),
            self.sig_fig(),
        )
    }
}

fn is_neg(x: f64) -> bool {
    x < 0.0
}

fn get_lhs(x: f64) -> f64 {
    x.trunc().abs()
}

fn get_rhs(x: f64) -> f64 {
    let xint = x.trunc();
    let frac = x - xint;
    frac.abs()
    //let s = format!("{:.12}", frac.abs()); //The 10 is arbitraty, but this condition puts a cap on sigfig size
    //let f: f64 = s.parse::<f64>().unwrap();
    //f
}

//fn is_decimal(x: f64) -> bool {
//    let r: f64 = x.trunc() as f64;
//    let l = x / r;
//    l > 1.0
//}

pub fn get_final_string(x: f64, lhs: f64, rhs: f64, neg: bool, sigfig: i64) -> String {
    let low_precision = matches!(sigfig, 1 | 2);
    if low_precision && !x.is_finite() {
        return x.to_string();
    }

    if lhs.abs() + rhs.abs() == 0.0 {
        "0".to_string()
    } else if lhs == 0.0 {
        if low_precision {
            let places = (sigfig - 1 - x.abs().log10().floor() as i64) as usize;
            let rounded = format!("{x:.places$}");
            return rounded
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string();
        }
        //n = ((floor(log10(abs(x))) + 1 - sigfig)
        //r =(10^n) * round(x / (10^n))
        let n = x.abs().log10().floor() + 1.0 - sigfig as f64;
        let r: f64 = 10f64.powf(n) * ((x / 10f64.powf(n)).round());
        let tmp_string = r.to_string();
        if tmp_string.len() > 13 {
            // 13 is arbitraty. There may be a more general solution here!
            // Problem: debug val: 0.0001 => final_string: "0.00009999999999999999"
            let j = (x.abs().log10().floor()).abs() as usize;
            if j >= sigfig as usize {
                // long tail sigfigs
                // 0.0001
                // 0.001
                let w = (x.abs().log10().floor()).abs() as usize;
                let fstring = format!("{r:.w$}");
                fstring
            } else {
                // standard lhs only sigs
                //-0.9527948462413667 -> -0.953
                let fstring = format!("{:.w$}", r, w = (sigfig as usize));
                fstring
            }
        } else {
            //println!("{:?}", tmp_string);
            tmp_string
        }
    } else if lhs.log10() + 1.0 >= sigfig as f64 {
        if rhs > 0.0 {
            let total = lhs + rhs;
            let total_string = total.to_string();
            let total_clone = total_string.clone();
            let split = total_clone.split('.');
            let vec: Vec<&str> = split.collect();
            let len_to_take = vec[0].len() + 1; // lhs + point
            if neg {
                //concatonate:
                //(-)
                //(lhs)
                //(point)
                //(-123.45 -> -123.)
                let pos_string = (total_string[..len_to_take]).to_string();
                let neg_string = "-".to_string();
                [neg_string, pos_string].join("")
            } else {
                //concatonate:
                //(lhs)
                //(point)
                //(123.45 -> 123.)
                total_string[..len_to_take].to_string()
            }
        } else if neg {
            //concatonate:
            //(-)
            //(lhs)
            //(-1234.0 -> -1234)
            let total = lhs + rhs;
            let total_string = total.to_string();
            let total_clone = total_string.clone();
            let split = total_clone.split('.');
            let vec: Vec<&str> = split.collect();
            let len_to_take = vec[0].len(); // lhs
            let pos_string = (total_string[..len_to_take]).to_string();
            let neg_string = "-".to_string();
            [neg_string, pos_string].join("")
        } else {
            //concatonate:
            //(lhs)
            //(1234.0 -> 1234)
            //(100.0 -> 100)
            //let total = lhs + rhs;
            //let total_string = total.to_string();
            let total_string = x.to_string();
            let total_clone = total_string.clone();
            let split = total_clone.split('.');
            let vec: Vec<&str> = split.collect();
            let len_to_take = vec[0].len(); // lhs
            total_string[..len_to_take].to_string()
        }
    } else if rhs == 0.0 {
        //concatonate:
        //(lhs)
        //(point)
        //+ sigfig - log10(lhs) from rhs
        let total_string = x.to_string();
        let total_clone = total_string.clone();
        let split = total_clone.split('.');
        let vec: Vec<&str> = split.collect();
        let len_to_take_lhs = vec[0].len(); // point -> +1 to sigfig
        total_string[..len_to_take_lhs].to_string()
    } else if sigfig == 2 {
        let rounded = format!("{x:.1}");
        let integer = rounded.split('.').next().unwrap_or(&rounded);
        // Rounding can carry into the integer part, leaving only the decimal point.
        if integer.trim_start_matches('-').len() >= 2 {
            format!("{integer}.")
        } else {
            rounded
        }
    } else if neg {
        //concatonate:
        //(-)
        //(lhs)
        //(point)
        //+ sigfig - log10(lhs) from rhs
        //(-12.345 -> -12.3)
        //(-1.2345 -> -1.23)
        // need a rhs arguments here
        //let total = lhs + rhs;
        //let total_string = total.to_string();
        let w: usize = (sigfig as usize) - 1;
        let x = format!("{x:.w$}");
        let total_string = x;
        let total_clone = total_string.clone();
        let split = total_clone.split('.');
        let vec: Vec<&str> = split.collect();
        let len_to_take_lhs = vec[0].len(); // point -> +1 to sigfig
                                            // The plus one at the end stands for the '.' character as lhs doesn't include it
        let len_to_take_rhs = std::cmp::min((sigfig as usize) - len_to_take_lhs, vec[1].len()) + 1;
        let len_to_take = len_to_take_lhs + len_to_take_rhs + 1;
        //println!("x: {:?}", x);
        total_string[..len_to_take].to_string()
    } else {
        //concatonate:
        //(lhs)
        //(point)
        //+ sigfig - log10(lhs) from rhs
        //(12.345 -> 12.3)
        //(1.2345 -> 1.23)
        // need a rhs arguments here
        //let total = lhs + rhs;
        //let total_string = total.to_string();
        let w: usize = (sigfig as usize) - 1;
        let x = format!("{x:.w$}");
        let total_string = x;
        let total_clone = total_string.clone();
        let split = total_clone.split('.');
        let vec: Vec<&str> = split.collect();
        let len_to_take_lhs = vec[0].len(); // point -> +1 to sigfig
        let len_to_take_rhs = ((sigfig + 1) as usize) - len_to_take_lhs;
        let len_to_take = len_to_take_lhs + len_to_take_rhs;

        if len_to_take >= total_string.len() {
            total_string
        } else {
            total_string[..len_to_take].to_string()
        }
    }
}

#[test]
fn test_one_and_two_significant_digits() {
    for (val, sigfig, expected) in [
        (0.0, 1, "0"),
        (f64::NAN, 1, "NaN"),
        (f64::NAN, 2, "NaN"),
        (f64::NEG_INFINITY, 1, "-inf"),
        (f64::INFINITY, 2, "inf"),
        (12345.0, 1, "12345"),
        (-123.45, 2, "-123."),
        (1.2345, 1, "1."),
        (-1.2345, 2, "-1.2"),
        (9.96, 2, "10."),
        (-9.96, 2, "-10."),
        (0.012345, 2, "0.012"),
        (-0.000012345, 2, "-0.000012"),
        (0.999, 2, "1"),
    ] {
        assert_eq!(DecimalSplits { val, sigfig }.final_string(), expected);
    }
}

#[test]
fn test_f12345() {
    let f12345 = vec![12345.0, 1234.50, 123.45, 12.345, 1.2345, 0.12345, 0.0];
    let test_sigfig = vec![3, 3, 3, 3, 3, 3, 3];
    let test_neg = vec![false, false, false, false, false, false, false];
    let test_lhs = vec![12345.0, 1234.0, 123.0, 12.0, 1.0, 0.0, 0.0];
    let test_rhs = vec![
        0.0,
        0.5,
        0.45000000000000284,
        0.34500000000000064,
        0.23449999999999993,
        0.12345,
        0.0,
    ];
    //let test_dec = vec![false, true, true, true, true, true, false];
    let test_final_string = vec!["12345", "1234.", "123.", "12.3", "1.23", "0.123", "0"];

    for i in 0..f12345.len() {
        let value = f12345[i];
        let x = DecimalSplits {
            val: value,
            sigfig: 3,
        };
        //println!("{:#?}", list);
        assert_eq!(x.val, f12345[i]);
        assert_eq!(x.sigfig, test_sigfig[i]);
        assert_eq!(x.neg(), test_neg[i]);
        assert_eq!(x.lhs(), test_lhs[i]);
        assert_eq!(x.rhs(), test_rhs[i]);
        //assert_eq!(x.dec(), test_dec[i]);
        assert_eq!(x.final_string(), test_final_string[i]);
    }
}

#[test]
fn test_f100() {
    let f100 = vec![100.0, 10.0, 1.0, 0.1, 0.01, 0.001, 0.0001];
    let test_sigfig = vec![3, 3, 3, 3, 3, 3, 3];
    let test_neg = vec![false, false, false, false, false, false, false];
    let test_lhs = vec![100.0, 10.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let test_rhs = vec![0.0, 0.0, 0.0, 0.1, 0.01, 0.001, 0.0001];
    //let test_dec = vec![false, false, false, true, true, true, true];
    let test_final_string = vec!["100", "10", "1", "0.1", "0.01", "0.001", "0.0001"];

    for i in 0..f100.len() {
        let value = f100[i];
        println!("{}", value);
        let x = DecimalSplits {
            val: value,
            sigfig: 3,
        };
        //println!("{:#?}", list);
        assert_eq!(x.val, f100[i]);
        assert_eq!(x.sigfig, test_sigfig[i]);
        assert_eq!(x.neg(), test_neg[i]);
        assert_eq!(x.lhs(), test_lhs[i]);
        assert_eq!(x.rhs(), test_rhs[i]);
        //assert_eq!(x.dec(), test_dec[i]);
        assert_eq!(x.final_string(), test_final_string[i]);
        println!("complete!");
    }
}

#[test]
fn test_fn100() {
    let f100 = vec![-100.0, -10.0, -1.0, -0.1, -0.01, -0.001, -0.0001];
    let test_sigfig = vec![3, 3, 3, 3, 3, 3, 3];
    let test_neg = vec![true, true, true, true, true, true, true];
    let test_lhs = vec![100.0, 10.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let test_rhs = vec![0.0, 0.0, 0.0, 0.1, 0.01, 0.001, 0.0001];
    //let test_dec = vec![false, false, false, true, true, true, true];
    let test_final_string = vec!["-100", "-10", "-1", "-0.1", "-0.01", "-0.001", "-0.0001"];

    for i in 0..f100.len() {
        let value = f100[i];
        println!("{}", value);
        let x = DecimalSplits {
            val: value,
            sigfig: 3,
        };
        //println!("{:#?}", list);
        assert_eq!(x.val, f100[i]);
        assert_eq!(x.sigfig, test_sigfig[i]);
        assert_eq!(x.neg(), test_neg[i]);
        assert_eq!(x.lhs(), test_lhs[i]);
        assert_eq!(x.rhs(), test_rhs[i]);
        //assert_eq!(x.dec(), test_dec[i]);
        assert_eq!(x.final_string(), test_final_string[i]);
        println!("complete!");
    }
}

#[test]
fn test_fn12345() {
    let f12345 = vec![-12345.0, -1234.50, -123.45, -12.345, -1.2345, -0.12345];
    let test_sigfig = vec![3, 3, 3, 3, 3, 3];
    let test_neg = vec![true, true, true, true, true, true, true];
    let test_lhs = vec![12345.0, 1234.0, 123.0, 12.0, 1.0, 0.0];
    let test_rhs = vec![
        0.0,
        0.5,
        0.45000000000000284,
        0.34500000000000064,
        0.23449999999999993,
        0.12345,
    ];
    //let test_dec = vec![false, true, true, true, true, true];
    let test_final_string = vec!["-12345", "-1234.", "-123.", "-12.3", "-1.23", "-0.123"];

    for i in 0..f12345.len() {
        let value = f12345[i];
        let x = DecimalSplits {
            val: value,
            sigfig: 3,
        };
        //println!("{:#?}", list);
        assert_eq!(x.val, f12345[i]);
        assert_eq!(x.sigfig, test_sigfig[i]);
        assert_eq!(x.neg(), test_neg[i]);
        assert_eq!(x.lhs(), test_lhs[i]);
        assert_eq!(x.rhs(), test_rhs[i]);
        //assert_eq!(x.dec(), test_dec[i]);
        assert_eq!(x.final_string(), test_final_string[i]);
    }
}

#[test]
fn test_long_double() {
    // the `rhs` break on this test. This is intentional
    // This problem led to the creation of `rhs_string_len` which counts
    // length after the final string has been generated.
    let long_double = vec![-3.33333333, -1.11111111, 3.33333333, 1.11111111];
    let test_sigfig = vec![3, 3, 3, 3];
    let test_neg = vec![true, true, false, false];
    let test_lhs = vec![3.0, 1.0, 3.0, 1.0];
    let _test_rhs = vec![0.33333333, 0.11111111, 0.33333333, 0.11111111];
    //let test_dec = vec![true, true, true, true];
    let test_final_string = vec!["-3.33", "-1.11", "3.33", "1.11"];

    for i in 0..long_double.len() {
        let value = long_double[i];
        let x = DecimalSplits {
            val: value,
            sigfig: 3,
        };
        //println!("{:#?}", list);
        assert_eq!(x.val, long_double[i]);
        assert_eq!(x.sigfig, test_sigfig[i]);
        assert_eq!(x.neg(), test_neg[i]);
        assert_eq!(x.lhs(), test_lhs[i]);
        //assert_eq!(list.rhs, test_rhs[i]);
        //assert_eq!(x.dec(), test_dec[i]);
        assert_eq!(x.final_string(), test_final_string[i]);
    }
}

#[test]
fn test_norms() {
    // the `rhs` break on this test. This is intentional
    // This problem led to the creation of `rhs_string_len` which counts
    // length after the final string has been generated.
    let long_double = vec![
        -0.7949012411113556,
        1.1597467493978901,
        -0.9527948462413667,
        -1.2055600489348273,
        -0.9964310089596907,
        0.3968466566707523,
        -0.7763342862202715,
        0.6893169466075251,
        //-0.8700625714479723,
    ];
    let test_sigfig = vec![
        3, 3, 3, 3, 3, 3, 3, 3,
        //3
    ];
    let test_lhs = vec![
        0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
        //0.0
    ];
    //let test_dec = vec![true, true, true, true];
    let test_final_string = vec![
        "-0.795", "1.16", "-0.953", "-1.21", "-0.996", "0.397", "-0.776", "0.689",
        //"-0.870",
    ];

    for i in 0..long_double.len() {
        let value = long_double[i];
        let x = DecimalSplits {
            val: value,
            sigfig: 3,
        };
        //println!("{:#?}", list);
        assert_eq!(x.val, long_double[i]);
        assert_eq!(x.sigfig, test_sigfig[i]);
        //assert_eq!(x.neg(), test_neg[i]);
        assert_eq!(x.lhs(), test_lhs[i]);
        //assert_eq!(list.rhs, test_rhs[i]);
        //assert_eq!(x.dec(), test_dec[i]);
        assert_eq!(x.final_string(), test_final_string[i]);
    }
}

// I am starting to doubt the utility of this test. I will keep it here while I think on it more.
//#[test]
//fn test_bug75() {
//    // the `rhs` break on this test. This is intentional
//    // This problem led to the creation of `rhs_string_len` which counts
//    // length after the final string has been generated.
//    let long_double = vec![-1.1];
//    let test_sigfig = vec![3];
//    let test_neg = vec![true];
//    let test_lhs = vec![1.0];
//    let _test_rhs = vec![0.1];
//    //let test_dec = vec![true];
//    let test_final_string = vec!["-1.1"];
//
//    for i in 0..long_double.len() {
//        let value = long_double[i];
//        let x = DecimalSplits {
//            val: value,
//            sigfig: 3,
//        };
//        //println!("{:#?}", x);
//        assert_eq!(x.val, long_double[i]);
//        assert_eq!(x.sigfig, test_sigfig[i]);
//        assert_eq!(x.neg(), test_neg[i]);
//        assert_eq!(x.lhs(), test_lhs[i]);
//        //assert_eq!(list.rhs, test_rhs[i]);
//        //assert_eq!(x.dec(), test_dec[i]);
//        assert_eq!(x.final_string(), test_final_string[i]);
//    }
//}
//
