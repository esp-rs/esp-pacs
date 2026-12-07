#[doc = "Register `RX_ST0` reader"]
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
    #[doc = "Bits 9:12 - Indicates the cycle number of reading Rx FIFO."]
    #[inline(always)]
    pub fn rx_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:31 - Indicates the current written bit number into Rx FIFO."]
    #[inline(always)]
    pub fn rx_fifo_wr_bit_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 13) & 0x0007_ffff)
    }
}
#[doc = "`RX_ST0` register"]
pub struct RX_ST0_SPEC;
unsafe impl crate::RegisterSpec for RX_ST0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
