#[doc = "Register `CROP_CTRL` writer"]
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
    #[doc = "Bit 0 - Write 1 to clear err st"]
    #[inline(always)]
    pub fn crop_sft_rst(&mut self) -> crate::BitWriter<'_, CROP_CTRL_SPEC> {
        <crate::BitWriter<'_, CROP_CTRL_SPEC>>::new(self, 0)
    }
}
#[doc = "`CROP_CTRL` register"]
pub struct CROP_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CROP_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
