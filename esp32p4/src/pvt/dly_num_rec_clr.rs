#[doc = "Register `DLY_NUM_REC_CLR` writer"]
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
    #[doc = "Bit 0 - needs field desc"]
    #[inline(always)]
    pub fn delay_num_rec_clr(&mut self) -> crate::BitWriter<'_, DLY_NUM_REC_CLR_SPEC> {
        <crate::BitWriter<'_, DLY_NUM_REC_CLR_SPEC>>::new(self, 0)
    }
}
#[doc = "`DLY_NUM_REC_CLR` register"]
pub struct DLY_NUM_REC_CLR_SPEC;
unsafe impl crate::RegisterSpec for DLY_NUM_REC_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
