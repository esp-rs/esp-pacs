#[doc = "Register `XTS_TRIGGER` writer"]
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
    #[doc = "Bit 0 - Set this bit to trigger the process of manual encryption calculation. This action should only be asserted when manual encryption status is 0. After this action, manual encryption status becomes 1. After calculation is done, manual encryption status becomes 2."]
    #[inline(always)]
    pub fn spi_xts_trigger(&mut self) -> crate::BitWriter<'_, XTS_TRIGGER_SPEC> {
        <crate::BitWriter<'_, XTS_TRIGGER_SPEC>>::new(self, 0)
    }
}
#[doc = "`XTS_TRIGGER` register"]
pub struct XTS_TRIGGER_SPEC;
unsafe impl crate::RegisterSpec for XTS_TRIGGER_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
