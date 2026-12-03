#[doc = "Register `INT_ENA_W1TC` writer"]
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
    #[doc = "Bit 0 - Write 1 to this field to deassert interrupt enable."]
    #[inline(always)]
    pub fn cocpu_tsens_wake_int_ena_w1tc(&mut self) -> crate::BitWriter<'_, INT_ENA_W1TC_SPEC> {
        <crate::BitWriter<'_, INT_ENA_W1TC_SPEC>>::new(self, 0)
    }
}
#[doc = "`INT_ENA_W1TC` register"]
pub struct INT_ENA_W1TC_SPEC;
unsafe impl crate::RegisterSpec for INT_ENA_W1TC_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
