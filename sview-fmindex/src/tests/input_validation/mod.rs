use crate::{
    FmIndexBuilder, BuildError,
    blocks::Block2,
    text_encoders::EncodingTable,
};

fn dna_encoding_table() -> EncodingTable {
    let symbols: &[&[u8]] = &[b"A", b"C", b"G", b"T"];
    EncodingTable::from_symbols(symbols)
}

// Only the header math runs here: nothing of the text size is allocated.
#[test]
#[cfg(target_pointer_width = "64")]
fn text_longer_than_position_type_is_rejected() {
    let max_len_of_u32 = u32::MAX as usize;

    let result = FmIndexBuilder::<u32, Block2<u64>, EncodingTable>::new(
        max_len_of_u32 + 1,
        4,
        dna_encoding_table(),
    );
    assert!(matches!(
        result,
        Err(BuildError::TextLengthOver(max, len))
            if max == u32::MAX as u64 && len == max_len_of_u32 + 1
    ));

    // The longest text that `u32` can address is still accepted.
    assert!(FmIndexBuilder::<u32, Block2<u64>, EncodingTable>::new(
        max_len_of_u32,
        4,
        dna_encoding_table(),
    ).is_ok());
    // `u64` accepts the length that `u32` rejects.
    assert!(FmIndexBuilder::<u64, Block2<u64>, EncodingTable>::new(
        max_len_of_u32 + 1,
        4,
        dna_encoding_table(),
    ).is_ok());
}
