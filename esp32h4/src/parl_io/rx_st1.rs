#[doc = "Register `RX_ST1` reader"]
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
    #[doc = "Bits 13:31 - Indicates the current read bit number from Rx FIFO."]
    #[inline(always)]
    pub fn rx_fifo_rd_bit_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 13) & 0x0007_ffff)
    }
}
#[doc = "`RX_ST1` register"]
pub struct RX_ST1_SPEC;
unsafe impl crate::RegisterSpec for RX_ST1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
