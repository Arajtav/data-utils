/// Calculates Shannon's entropy.
/// The result is normalized from 0 to 1.
pub fn entropy<D: AsRef<[u8]>>(data: D) -> f64 {
    let data = data.as_ref();

    let mut points = [0.0; 256];
    for &b in data {
        points[b as usize] += 1.0;
    }

    let mut entropy = 0.0;
    let len_inv = 1.0 / data.len() as f64;
    for i in 0..256 {
        if points[i] != 0.0 {
            let freq = points[i] * len_inv;
            entropy -= freq * freq.log2()
        }
    }

    entropy / 8.0
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! assert_delta {
        ($x:expr, $y:expr, $d:expr) => {
            assert!(($x - $y).abs() < $d);
        };
    }

    #[test]
    fn test_empty() {
        assert_eq!(entropy(""), 0.0);
    }

    #[test]
    fn test_zero() {
        let data = [128; 100];
        assert_eq!(entropy(&data), 0.0);
    }

    #[test]
    fn test_max() {
        let data: [u8; 256] = std::array::from_fn(|i| i as u8);
        assert_delta!(entropy(&data), 1.0, f64::EPSILON);
    }

    #[test]
    fn test_two_values() {
        let data: [u8; 100] = std::array::from_fn(|i| if i < 50 { 0 } else { 255 });
        assert_delta!(entropy(&data), 0.125, f64::EPSILON);
    }

    #[test]
    fn test_four_values() {
        let data: [u8; 512] = std::array::from_fn(|i| i as u8 % 4);
        assert_delta!(entropy(&data), 0.25, f64::EPSILON);
    }
}
