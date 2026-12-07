#[doc = "Register `WDATAB` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - NA"]
    #[inline(always)]
    pub fn wdatab(&mut self) -> crate::FieldWriter<'_, WDATAB_SPEC, 8> {
        <crate::FieldWriter<'_, WDATAB_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn wdata_end(&mut self) -> crate::BitWriter<'_, WDATAB_SPEC> {
        <crate::BitWriter<'_, WDATAB_SPEC>>::new(self, 8)
    }
}
#[doc = "`WDATAB` register"]
pub struct WDATAB_SPEC;
unsafe impl crate::RegisterSpec for WDATAB_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
