use crate::{
    bits::BitBuffer,
    version::{Level, Version},
};

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Numeric = 0b0001,
    Alphanumeric = 0b0010,
    Byte = 0b0100,
    Kanji = 0b1000,
}
const BYTE: usize = 8;

const CODEWORD_1: u32 = 0xEC;
const CODEWORD_2: u32 = 0x11;

pub fn encode(message: &str, mode: Mode, version: &Version, level: Level) -> Vec<u8> {
    let mut buffer = BitBuffer::new();

    let char_count_bits = version.char_count_bits(mode);
    match mode {
        Mode::Numeric => push_numeric_segment(&mut buffer, message, char_count_bits),
        Mode::Alphanumeric => push_alphanumeric_segment(&mut buffer, message, char_count_bits),
        Mode::Byte => push_byte_segment(&mut buffer, message, char_count_bits),
        Mode::Kanji => push_kanji_segment(&mut buffer, message, char_count_bits),
    }

    let capacity = version.capacity(level);

    let bits_left = capacity.max_bits() - buffer.len();
    buffer.push_bits(0, std::cmp::min(4, bits_left)); // terminator

    // while not a multiple of 8, push a bit until it is
    while buffer.len() % BYTE != 0 {
        buffer.push_bits(0, 1);
    }

    let words_left = capacity.calc_words_left(&buffer);
    for i in 0..words_left {
        let even = i % 2 == 0;
        let pad = if even { CODEWORD_1 } else { CODEWORD_2 };
        buffer.push_bits(pad, BYTE);
    }

    return buffer.to_bytes();
}

pub fn final_bit_stream(data: &[u8], ec: &[u8], remainder_bits: usize) -> Vec<bool> {
    let mut buffer = BitBuffer::new();

    // data .. error correction codes
    let chain = data.iter().chain(ec);

    for &byte in chain {
        buffer.push_bits(u32::from(byte), BYTE);
    }

    buffer.push_bits(0, remainder_bits);

    return buffer.bits().to_vec();
}

fn push_byte_segment(buffer: &mut BitBuffer, message: &str, char_count_bits: usize) {
    buffer.push_bits(Mode::Byte as u32, 4);
    buffer.push_bits(
        message
            .len()
            .try_into()
            .expect("usize value exceeded u32::MAX"),
        char_count_bits,
    );

    for byte in message.bytes() {
        buffer.push_bits(u32::from(byte), BYTE); // each byte of the message
    }
}

fn push_numeric_segment(buffer: &mut BitBuffer, message: &str, char_count_bits: usize) {
    unimplemented!()
}
fn push_alphanumeric_segment(buffer: &mut BitBuffer, message: &str, char_count_bits: usize) {
    unimplemented!()
}
fn push_kanji_segment(buffer: &mut BitBuffer, message: &str, char_count_bits: usize) {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use crate::{gf::Gf256, reed_solomon::error_correction_codewords, version::Version};

    use super::*;

    #[test]
    fn byte_segment_for_hi_is_mode_count_then_bytes() {
        let mut bb = BitBuffer::new();
        push_byte_segment(&mut bb, "hi", 8);

        // mode 0100, count 00000010, h 01101000, i 01101001. No terminator.
        assert_eq!(bb.len(), 28);
        assert_eq!(bb.to_bit_string(), "0100000000100110100001101001");
    }

    #[test]
    fn hi_encodes_to_the_checkpoint_codewords() {
        // checkpoints/README.md, step 11: 40 26 86 90, then EC 11 repeated 38 times.
        let mut expected = vec![0x40, 0x26, 0x86, 0x90];
        for _ in 0..38 {
            expected.push(0xEC);
            expected.push(0x11);
        }

        let version = Version::new(4);
        assert_eq!(encode("hi", Mode::Byte, &version, Level::L), expected);
    }

    #[test]
    fn empty_message_is_all_padding_after_the_header() {
        let version = Version::new(4);
        let bytes = encode("", Mode::Byte, &version, Level::L);

        assert_eq!(bytes.len(), version.capacity(Level::L).data_codewords);
        // mode 0100, count 00000000, terminator 0000 = 40 00, then the pads.
        assert_eq!(&bytes[..4], &[0x40, 0x00, 0xEC, 0x11]);
    }

    #[test]
    fn longest_message_leaves_no_room_for_pad_codewords() {
        let version = Version::new(4);
        let bytes = encode(&"a".repeat(78), Mode::Byte, &&version, Level::L);

        assert_eq!(bytes.len(), version.capacity(Level::L).data_codewords);
        // 'a' is 0x61. Shifted 4 bits by the header, the stream ends 6 1 6 1 0,
        // where the final 0 is the terminator.
        assert_eq!(&bytes[78..], &[0x16, 0x10]);
    }

    #[test]
    fn count_is_in_bytes_not_characters() {
        let version = Version::new(4);
        // 'é' is 2 bytes in UTF-8 and the crab is 4, so 2 characters but 6 bytes.
        let bytes = encode("é🦀", Mode::Byte, &version, Level::L);

        // mode 0100 then count 00000110: the first 12 bits are 0x406.
        assert_eq!(bytes[0], 0x40);
        assert_eq!(bytes[1] >> 4, 0x6);
    }

    #[test]
    #[should_panic]
    fn message_over_78_bytes_is_rejected() {
        let version = Version::new(4);
        encode(&"a".repeat(79), Mode::Byte, &version, Level::L);
    }

    #[test]
    fn final_bit_stream_is_807() {
        let version = Version::new(4);
        let gf = Gf256::new();
        let data = encode("hi", Mode::Byte, &version, Level::L);
        let ec = error_correction_codewords(&gf, &data, 20);

        let version = Version::new(4);

        let result = final_bit_stream(&data, &ec, version.remainder_bits());

        assert_eq!(result.len(), 807);
    }
}
