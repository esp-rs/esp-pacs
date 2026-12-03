#[doc = "Register `OUTFIFO_STATUS1_CH2` reader"]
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
    #[doc = "Bits 0:5 - The register stores the byte number of the data in L1 Tx FIFO for Tx channel 2."]
    #[inline(always)]
    pub fn l1outfifo_cnt_ch2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:9 - The register stores the byte number of the data in L2 Tx FIFO for Tx channel 2."]
    #[inline(always)]
    pub fn l2outfifo_cnt_ch2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x0f) as u8)
    }
}
#[doc = "`OUTFIFO_STATUS1_CH2` register"]
pub struct OUTFIFO_STATUS1_CH2_SPEC;
unsafe impl crate::RegisterSpec for OUTFIFO_STATUS1_CH2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
