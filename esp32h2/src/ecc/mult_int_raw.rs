#[doc = "Register `MULT_INT_RAW` reader"]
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
    #[doc = "Bit 0 - The raw interrupt status bit for the ecc_calc_done_int interrupt"]
    #[inline(always)]
    pub fn calc_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`MULT_INT_RAW` register"]
pub struct MULT_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for MULT_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
