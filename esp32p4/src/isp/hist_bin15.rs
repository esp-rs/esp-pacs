#[doc = "Register `HIST_BIN15` reader"]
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
    #[doc = "Bits 0:16 - this field represents result of histogram bin 15"]
    #[inline(always)]
    pub fn hist_bin_15(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "`HIST_BIN15` register"]
pub struct HIST_BIN15_SPEC;
unsafe impl crate::RegisterSpec for HIST_BIN15_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
