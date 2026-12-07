#[doc = "Register `LP_CORE_DMACTIVE_LPCORE` reader"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn lp_core_dmactive_lpcore(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`LP_CORE_DMACTIVE_LPCORE` register"]
pub struct LP_CORE_DMACTIVE_LPCORE_SPEC;
unsafe impl crate::RegisterSpec for LP_CORE_DMACTIVE_LPCORE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
