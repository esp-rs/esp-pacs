#[doc = "Register `EXTMEM_REJECT_INT_CLR` writer"]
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
    #[doc = "Bit 0 - Set this bit to clear the EXTMEM_REJECT_INT interrupt."]
    #[inline(always)]
    pub fn extmem_reject_int_clr(&mut self) -> crate::BitWriter<'_, EXTMEM_REJECT_INT_CLR_SPEC> {
        <crate::BitWriter<'_, EXTMEM_REJECT_INT_CLR_SPEC>>::new(self, 0)
    }
}
#[doc = "`EXTMEM_REJECT_INT_CLR` register"]
pub struct EXTMEM_REJECT_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for EXTMEM_REJECT_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
