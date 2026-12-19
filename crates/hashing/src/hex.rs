/// Why a hex string was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HexError {
    #[error("expected {expected} hex digits, got {got}")]
    Length { expected: usize, got: usize },
    #[error("only the digits 0-9 and a-f are allowed")]
    Digit,
}

/// Parses exactly `2 * N` hex digits, either case. Signs, prefixes and spaces are refused.
pub(crate) fn decode<const N: usize>(s: &str) -> Result<[u8; N], HexError> {
    let digits = s.as_bytes();
    if digits.len() != 2 * N {
        return Err(HexError::Length { expected: 2 * N, got: digits.len() });
    }
    let mut out = [0; N];
    for (byte, &[hi, lo]) in out.iter_mut().zip(digits.as_chunks::<2>().0) {
        *byte = nibble(hi)? << 4 | nibble(lo)?;
    }
    Ok(out)
}

fn nibble(c: u8) -> Result<u8, HexError> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err(HexError::Digit),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_refuses() {
        assert_eq!(decode::<2>("0aFf"), Ok([0x0a, 0xff]));
        assert_eq!(decode::<2>("0af"), Err(HexError::Length { expected: 4, got: 3 }));
        assert_eq!(decode::<2>("+0af"), Err(HexError::Digit));
        assert_eq!(decode::<2>("0a f"), Err(HexError::Digit));
        assert_eq!(decode::<1>("é"), Err(HexError::Digit));
    }
}
