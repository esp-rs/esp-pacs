#[doc = "Register `CACHE_REDUNDANCY_SIG4` reader"]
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
    #[doc = "Bits 0:3 - Those bits are prepared for ECO."]
    #[inline(always)]
    pub fn cache_redcy_sig4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
#[doc = "`CACHE_REDUNDANCY_SIG4` register"]
pub struct CACHE_REDUNDANCY_SIG4_SPEC;
unsafe impl crate::RegisterSpec for CACHE_REDUNDANCY_SIG4_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
