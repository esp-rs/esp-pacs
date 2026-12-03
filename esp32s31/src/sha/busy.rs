#[doc = "Register `BUSY` reader"]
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
    #[doc = "Bit 0 - Represents the states of SHA accelerator. \\\\ 0: idle\\\\ 1: busy\\\\"]
    #[inline(always)]
    pub fn state(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`BUSY` register"]
pub struct BUSY_SPEC;
unsafe impl crate::RegisterSpec for BUSY_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
