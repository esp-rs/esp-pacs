#[doc = "Register `GMAC1_PAD_BIST_CFG` writer"]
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
    #[doc = "Bit 0 - Write 1 to start gmac1 pad bist"]
    #[inline(always)]
    pub fn gmac1_pad_bist_start(&mut self) -> crate::BitWriter<'_, GMAC1_PAD_BIST_CFG_SPEC> {
        <crate::BitWriter<'_, GMAC1_PAD_BIST_CFG_SPEC>>::new(self, 0)
    }
}
#[doc = "`GMAC1_PAD_BIST_CFG` register"]
pub struct GMAC1_PAD_BIST_CFG_SPEC;
unsafe impl crate::RegisterSpec for GMAC1_PAD_BIST_CFG_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
