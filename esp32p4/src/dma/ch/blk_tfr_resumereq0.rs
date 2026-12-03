#[doc = "Register `BLK_TFR_RESUMEREQ0` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_blk_tfr_resumereq(&mut self) -> crate::BitWriter<'_, BLK_TFR_RESUMEREQ0_SPEC> {
        <crate::BitWriter<'_, BLK_TFR_RESUMEREQ0_SPEC>>::new(self, 0)
    }
}
#[doc = "`BLK_TFR_RESUMEREQ0` register"]
pub struct BLK_TFR_RESUMEREQ0_SPEC;
unsafe impl crate::RegisterSpec for BLK_TFR_RESUMEREQ0_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
