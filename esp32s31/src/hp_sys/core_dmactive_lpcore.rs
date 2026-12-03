#[doc = "Register `CORE_DMACTIVE_LPCORE` reader"]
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
    #[doc = "Bit 0 - hp core dmactive_lpcore value"]
    #[inline(always)]
    pub fn core_dmactive_lpcore(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`CORE_DMACTIVE_LPCORE` register"]
pub struct CORE_DMACTIVE_LPCORE_SPEC;
unsafe impl crate::RegisterSpec for CORE_DMACTIVE_LPCORE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
