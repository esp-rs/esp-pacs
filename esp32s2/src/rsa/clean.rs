#[doc = "Register `CLEAN` reader"]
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
    #[doc = "Bit 0 - The content of this bit is 1 when memories complete initialization."]
    #[inline(always)]
    pub fn clean(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`CLEAN` register"]
pub struct CLEAN_SPEC;
unsafe impl crate::RegisterSpec for CLEAN_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
