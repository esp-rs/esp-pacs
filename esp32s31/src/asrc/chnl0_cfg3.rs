#[doc = "Register `CHNL0_CFG3` writer"]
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
    #[doc = "Bit 0 - Set this bit to reset channel0."]
    #[inline(always)]
    pub fn chnl0_reset(&mut self) -> crate::BitWriter<'_, CHNL0_CFG3_SPEC> {
        <crate::BitWriter<'_, CHNL0_CFG3_SPEC>>::new(self, 0)
    }
}
#[doc = "`CHNL0_CFG3` register"]
pub struct CHNL0_CFG3_SPEC;
unsafe impl crate::RegisterSpec for CHNL0_CFG3_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
