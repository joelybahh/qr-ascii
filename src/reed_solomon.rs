use crate::gf::Gf256;

pub fn error_correction_codewords(gf: &Gf256, data: &[u8], n: usize) -> Vec<u8> {
    let generated = build_generator_polynomial(gf, n);

    let mut list = data.to_vec();
    list.resize(data.len() + n, 0);

    // For each index i in the data part of the list,
    // make list[i] become 0 by XORing in a scaled copy of gen.
    for i in 0..data.len() {
        let current = list[i];

        if current == 0 {
            continue;
        }

        let scaled = multiply_polynomial(gf, generated.clone(), vec![current]);

        for j in 0..scaled.len() {
            list[i + j] ^= scaled[j];
        }
    }

    return list[data.len()..].to_vec();
}

pub fn build_generator_polynomial(gf: &Gf256, n: usize) -> Vec<u8> {
    let mut result = vec![1u8];

    for i in 0..n {
        result = multiply_polynomial(gf, result, vec![1, gf.value_at_pos(i)]);
    }

    return result;
}

pub fn multiply_polynomial(gf: &Gf256, a: Vec<u8>, b: Vec<u8>) -> Vec<u8> {
    let length = a.len() + b.len() - 1;

    let mut result = vec![0u8; length];

    for i in 0..a.len() {
        for j in 0..b.len() {
            let res = gf.mul(a[i], b[j]);
            result[i + j] ^= res;
        }
    }

    return result;
}

#[cfg(test)]
mod tests {
    use crate::{
        encode::{self, Mode},
        version::{Level, Version},
    };

    use super::*;

    #[test]
    fn generator_for_2_codewords() {
        let gf = Gf256::new();
        assert_eq!(build_generator_polynomial(&gf, 2), [1, 3, 2]);
    }

    #[test]
    fn generator_for_7_codewords() {
        let gf = Gf256::new();
        assert_eq!(
            build_generator_polynomial(&gf, 7),
            [1, 127, 122, 154, 164, 11, 68, 117]
        );
    }

    // The one this project uses: Version 4 at level L has 20 error correction codewords.
    #[test]
    fn generator_for_20_codewords() {
        let gf = Gf256::new();
        assert_eq!(
            build_generator_polynomial(&gf, 20),
            [
                1, 152, 185, 240, 5, 111, 99, 6, 220, 112, 150, 69, 36, 187, 22, 228, 198, 121,
                121, 165, 174
            ]
        );
    }

    #[test]
    fn hello_world_matches_thonky() {
        let gf = Gf256::new();
        let data: [u8; 16] = [
            32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17,
        ];

        assert_eq!(
            error_correction_codewords(&gf, &data, 10),
            [196, 35, 39, 119, 235, 215, 231, 226, 93, 23]
        )
    }

    #[test]
    fn hi_matches_checkpoint() {
        let gf = Gf256::new();

        let version = Version::new(4);
        let data = encode::encode("hi", Mode::Byte, &version, Level::L);
        assert_eq!(
            error_correction_codewords(&gf, &data, 20),
            [
                45, 27, 85, 114, 57, 155, 102, 22, 240, 178, 58, 234, 239, 154, 65, 190, 245, 102,
                113, 73
            ]
        );
    }

    #[test]
    fn zero_data_gives_n_zero_codewords() {
        let gf = Gf256::new();

        let n = 10;

        let data = vec![0u8; 16];
        let expect = vec![0u8; n];

        assert_eq!(error_correction_codewords(&gf, &data, n), expect);
    }
}
