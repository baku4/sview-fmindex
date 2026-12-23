/// Seals `Position` and `Vector`.
pub trait Sealed {}

impl Sealed for u16 {}
impl Sealed for u32 {}
impl Sealed for u64 {}
impl Sealed for u128 {}
