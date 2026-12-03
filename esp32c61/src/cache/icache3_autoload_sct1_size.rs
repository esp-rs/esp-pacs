#[doc = "Register `ICACHE3_AUTOLOAD_SCT1_SIZE` reader"]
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
    #[doc = "Bits 0:27 - Reserved"]
    #[inline(always)]
    pub fn icache3_autoload_sct1_size(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
#[doc = "`ICACHE3_AUTOLOAD_SCT1_SIZE` register"]
pub struct ICACHE3_AUTOLOAD_SCT1_SIZE_SPEC;
unsafe impl crate::RegisterSpec for ICACHE3_AUTOLOAD_SCT1_SIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
