#[doc = "Register `TX_ST0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 6:12 - Indicates the cycle number of reading Tx FIFO."]
    #[inline(always)]
    pub fn tx_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x7f) as u8)
    }
    #[doc = "Bits 13:31 - Indicates the current read bit number from Tx FIFO."]
    #[inline(always)]
    pub fn tx_fifo_rd_bit_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 13) & 0x0007_ffff)
    }
}
#[doc = "`TX_ST0` register"]
pub struct TX_ST0_SPEC;
unsafe impl crate::RegisterSpec for TX_ST0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
