#[doc = "Register `INT_ST` reader"]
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
    #[doc = "Bit 0 - The masked interrupt status of EFUSE_READ_DONE_INT."]
    #[inline(always)]
    pub fn read_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The masked interrupt status of EFUSE_PGM_DONE_INT."]
    #[inline(always)]
    pub fn pgm_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`INT_ST` register"]
pub struct INT_ST_SPEC;
unsafe impl crate::RegisterSpec for INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
