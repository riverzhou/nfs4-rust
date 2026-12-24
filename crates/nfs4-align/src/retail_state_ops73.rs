//! Seventy-third small batch: exponential sigmoid and next-prime rounding.

/// `sub_500E60`: logistic-shaped curve from x87 exp2/pow formula.
pub fn sub_500e60(a1: f32) -> f32 {
    let v1 = std::f64::consts::LOG2_E * ((f64::from(a1) - 0.5) * -12.56636);
    let result = 1.0 - 0.8 / (2.0f64.powf(v1) + 1.0);
    result as f32
}
/// `sub_57C9F0`: first prime i >= ceil(a1*a2) (original trial division from2).
pub fn sub_57c9f0(a1: f32, a2: f32) -> i32 {
    let mut i = (f64::from(a1) * f64::from(a2)).ceil() as i32;
    loop {
        let mut j = 2i32;
        while j <= i && i % j != 0 {
            j += 1;
        }
        if j == i {
            break;
        }
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sigmoid_and_next_prime_match_decompile() {
        assert!((f64::from(sub_500e60(0.5)) - 0.6).abs() < 1e-6);
        assert!((f64::from(sub_500e60(1.0)) - 0.201_491_18).abs() < 1e-6);
        assert!((f64::from(sub_500e60(0.0)) - 0.998_508_82).abs() < 1e-6);
        assert!((f64::from(sub_500e60(-1.0)) - 0.999_999_99).abs() < 1e-6);
        assert_eq!(sub_57c9f0(10.1, 1.0), 11);
        assert_eq!(sub_57c9f0(14.0, 1.0), 17);
        assert_eq!(sub_57c9f0(14.0, 2.0), 29);
        assert_eq!(sub_57c9f0(2.0, 1.0), 2);
    }
}
